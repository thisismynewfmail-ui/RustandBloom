//! Talking to a server that speaks the OpenAI chat protocol.
//!
//! What a server is willing to say about itself differs: llama.cpp answers at `/props`,
//! vLLM and LM Studio put a context length in the model list, Ollama has `/api/show`.
//! Each is tried; whatever is learned is kept.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::time::Duration;

/// Everything about how the model is asked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dial {
    /// base address, up to and including `/v1`
    pub url: String,
    pub key: String,
    pub model: String,
    pub context: u32,
    pub most: u32,
    pub temp: f32,
    pub top_p: f32,
    pub top_k: i32,
    pub min_p: f32,
    pub repeat: f32,
    /// 0 off, 1 low, 2 middling, 3 high
    pub think: u8,
    /// how many may be asked for at once
    #[serde(default = "two")]
    pub abreast: u8,
}
fn two() -> u8 {
    2
}
impl Default for Dial {
    fn default() -> Self {
        Dial { url: "http://10.0.0.125:5080/v1".into(), key: String::new(), model: String::new(), context: 8192, most: 400, temp: 0.8, top_p: 0.95, top_k: 40, min_p: 0.05, repeat: 1.05, think: 0, abreast: 2 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Who { System, User, Assistant, Tool }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    pub role: Who,
    pub content: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<Call>,
    /// which call this answers
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reply_to: String,
}
impl Turn {
    pub fn new(role: Who, content: impl Into<String>) -> Turn {
        Turn { role, content: content.into(), calls: vec![], reply_to: String::new() }
    }
    fn wire(&self) -> Value {
        let mut m = json!({ "role": self.role, "content": self.content });
        if !self.calls.is_empty() {
            m["tool_calls"] = self.calls.iter().map(|c| json!({ "id": c.id, "type": "function", "function": { "name": c.name, "arguments": c.args.to_string() } })).collect();
        }
        if !self.reply_to.is_empty() {
            m["tool_call_id"] = json!(self.reply_to);
        }
        m
    }
}

/// Something the model wants done.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Call {
    pub id: String,
    pub name: String,
    pub args: Value,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reply {
    pub text: String,
    pub thought: String,
    pub calls: Vec<Call>,
    pub used: (u32, u32),
}

/// A tool as the model is told of it: name, what it is for, and its arguments as
/// `name: kind - meaning`; kinds are `text number yes` or a list of choices `a|b|c`.
pub struct Tool {
    pub name: &'static str,
    pub about: &'static str,
    pub args: &'static [(&'static str, &'static str, &'static str)],
}
impl Tool {
    fn wire(&self) -> Value {
        let mut props = Map::new();
        for (n, kind, about) in self.args {
            let v = match *kind {
                "text" => json!({ "type": "string", "description": about }),
                "number" => json!({ "type": "number", "description": about }),
                "yes" => json!({ "type": "boolean", "description": about }),
                list => json!({ "type": "string", "enum": list.split('|').collect::<Vec<_>>(), "description": about }),
            };
            props.insert(n.to_string(), v);
        }
        let need: Vec<&str> = self.args.iter().filter(|a| !a.2.starts_with("optional")).map(|a| a.0).collect();
        json!({ "type": "function", "function": { "name": self.name, "description": self.about, "parameters": { "type": "object", "properties": props, "required": need } } })
    }
}

fn agent(secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(4)).timeout(Duration::from_secs(secs)).build()
}
fn sign(r: ureq::Request, key: &str) -> ureq::Request {
    if key.is_empty() { r } else { r.set("Authorization", &format!("Bearer {key}")) }
}
fn plain(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, r) => {
            let body = r.into_string().unwrap_or_default();
            let why = serde_json::from_str::<Value>(&body).ok().and_then(|v| v["error"]["message"].as_str().or(v["error"].as_str()).map(str::to_string)).unwrap_or(body);
            format!("The server answered {code}: {}", why.chars().take(300).collect::<String>())
        }
        ureq::Error::Transport(t) => format!("Nobody answers there ({})", t.kind()),
    }
}

/// Ask for the next thing to be said.
pub fn chat(d: &Dial, turns: &[Turn], tools: &[&Tool], secs: u64) -> Result<Reply, String> {
    let mut b = json!({
        "messages": turns.iter().map(Turn::wire).collect::<Vec<_>>(),
        "max_tokens": d.most + [0, 512, 2048, 8192][d.think.min(3) as usize],
        "temperature": d.temp, "top_p": d.top_p, "top_k": d.top_k, "min_p": d.min_p, "repeat_penalty": d.repeat, "repetition_penalty": d.repeat,
        "stream": false,
        "chat_template_kwargs": { "enable_thinking": d.think > 0, "thinking": d.think > 0 },
    });
    if !d.model.is_empty() {
        b["model"] = json!(d.model);
    }
    if d.think > 0 {
        b["reasoning_effort"] = json!(["low", "low", "medium", "high"][d.think.min(3) as usize]);
    }
    if !tools.is_empty() {
        b["tools"] = tools.iter().map(|t| t.wire()).collect();
        b["tool_choice"] = json!("auto");
    }
    let url = format!("{}/chat/completions", d.url.trim_end_matches('/'));
    let send = |b: &Value| sign(agent(secs).post(&url), &d.key).send_json(b.clone());
    let r = match send(&b) {
        // strict servers refuse what they do not know: ask again in the plainest terms
        Err(ureq::Error::Status(400 | 422, _)) => {
            for k in ["top_k", "min_p", "repeat_penalty", "repetition_penalty", "chat_template_kwargs", "reasoning_effort"] {
                b.as_object_mut().expect("made above").remove(k);
            }
            send(&b)
        }
        r => r,
    };
    let v: Value = r.map_err(plain)?.into_json().map_err(|e| format!("The answer made no sense: {e}"))?;
    read(&v)
}

fn read(v: &Value) -> Result<Reply, String> {
    let m = &v["choices"][0]["message"];
    if m.is_null() {
        return Err("The answer was empty.".into());
    }
    let mut text = m["content"].as_str().unwrap_or("").to_string();
    let mut thought = m["reasoning_content"].as_str().or(m["reasoning"].as_str()).unwrap_or("").to_string();
    // some servers leave the thinking in
    if let Some(end) = text.find("</think>") {
        let from = text.find("<think>").map_or(0, |i| i + 7).min(end);
        thought = text[from..end].trim().to_string();
        text = text[end + 8..].to_string();
    }
    let mut calls: Vec<Call> = m["tool_calls"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(i, c)| {
            let f = &c["function"];
            let args = match &f["arguments"] { Value::String(s) => serde_json::from_str(s).unwrap_or(json!({})), o => o.clone() };
            Some(Call { id: c["id"].as_str().map_or(format!("call_{i}"), str::to_string), name: f["name"].as_str()?.to_string(), args })
        })
        .collect();
    // and small models write their calls out as text
    while let Some(a) = text.find("<tool_call>") {
        let b = text[a..].find("</tool_call>").map_or(text.len(), |i| a + i);
        if let Ok(j) = serde_json::from_str::<Value>(text[a + 11..b].trim()) {
            if let Some(n) = j["name"].as_str() {
                calls.push(Call { id: format!("call_{}", calls.len()), name: n.into(), args: j["arguments"].clone() });
            }
        }
        text.replace_range(a..(b + 12).min(text.len()), "");
    }
    let u = &v["usage"];
    Ok(Reply { text: text.trim().to_string(), thought, calls, used: (u["prompt_tokens"].as_u64().unwrap_or(0) as u32, u["completion_tokens"].as_u64().unwrap_or(0) as u32) })
}

/// What a server says of itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct About {
    pub model: String,
    pub models: Vec<String>,
    pub context: u32,
    pub template: String,
    /// sampling defaults under our own names: `temp top_p top_k min_p repeat`
    pub sampling: Vec<(String, f32)>,
}

pub fn inspect(url: &str, key: &str) -> Result<About, String> {
    let base = url.trim().trim_end_matches('/');
    let root = base.strip_suffix("/v1").unwrap_or(base);
    let get = |u: String| -> Result<Value, String> { sign(agent(8).get(&u), key).call().map_err(plain)?.into_json().map_err(|e| e.to_string()) };
    let mut a = About::default();
    let list = get(format!("{base}/models"))?;
    for m in list["data"].as_array().or(list["models"].as_array()).into_iter().flatten() {
        if let Some(n) = m["id"].as_str().or(m["name"].as_str()) {
            a.models.push(n.to_string());
        }
        for c in [&m["max_model_len"], &m["max_context_length"], &m["context_length"], &m["meta"]["n_ctx"], &m["meta"]["n_ctx_train"]] {
            if a.context == 0 {
                a.context = c.as_u64().unwrap_or(0) as u32;
            }
        }
    }
    a.model = a.models.first().cloned().unwrap_or_default();
    if let Ok(p) = get(format!("{root}/props")) {
        a.template = p["chat_template"].as_str().unwrap_or("").to_string();
        let g = &p["default_generation_settings"];
        let s = if g["params"].is_object() { &g["params"] } else { g };
        if let Some(n) = g["n_ctx"].as_u64().or(p["n_ctx"].as_u64()) {
            a.context = n as u32;
        }
        for (ours, theirs) in [("temp", "temperature"), ("top_p", "top_p"), ("top_k", "top_k"), ("min_p", "min_p"), ("repeat", "repeat_penalty")] {
            if let Some(v) = s[theirs].as_f64() {
                a.sampling.push((ours.into(), v as f32));
            }
        }
    }
    if a.template.is_empty() && !a.model.is_empty() {
        // Ollama keeps its template with the model
        if let Ok(r) = sign(agent(8).post(&format!("{root}/api/show")), key).send_json(json!({ "model": a.model })) {
            if let Ok(v) = r.into_json::<Value>() {
                a.template = v["template"].as_str().unwrap_or("").to_string();
                if let Some(c) = v["model_info"].as_object().and_then(|m| m.iter().find(|(k, _)| k.ends_with("context_length"))).and_then(|(_, v)| v.as_u64()) {
                    a.context = c as u32;
                }
                // its defaults are lines of `name value`
                for l in v["parameters"].as_str().unwrap_or("").lines() {
                    let mut w = l.split_whitespace();
                    if let (Some(k), Some(x)) = (w.next(), w.next().and_then(|x| x.parse::<f32>().ok())) {
                        if let Some(o) = [("temperature", "temp"), ("top_p", "top_p"), ("top_k", "top_k"), ("min_p", "min_p"), ("repeat_penalty", "repeat")].iter().find(|p| p.0 == k) {
                            a.sampling.push((o.1.into(), x));
                        }
                    }
                }
            }
        }
    }
    Ok(a)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// A stand-in server: answers each request with what `f` makes of its path and body.
    pub fn serve(f: impl Fn(&str, &Value) -> (u16, Value) + Send + 'static) -> (String, Arc<Mutex<Vec<(String, Value)>>>) {
        let l = TcpListener::bind("127.0.0.1:0").expect("a port");
        let at = format!("http://{}/v1", l.local_addr().expect("bound"));
        let heard: Arc<Mutex<Vec<(String, Value)>>> = Arc::default();
        let log = heard.clone();
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                let mut r = BufReader::new(s);
                let mut line = String::new();
                if r.read_line(&mut line).unwrap_or(0) == 0 {
                    continue;
                }
                let path = line.split_whitespace().nth(1).unwrap_or("/").to_string();
                let mut n = 0;
                loop {
                    let mut h = String::new();
                    let _ = r.read_line(&mut h);
                    if h.trim().is_empty() {
                        break;
                    }
                    if let Some(v) = h.to_ascii_lowercase().strip_prefix("content-length:") {
                        n = v.trim().parse().unwrap_or(0);
                    }
                }
                let mut b = vec![0; n];
                let _ = r.read_exact(&mut b);
                let v: Value = serde_json::from_slice(&b).unwrap_or(Value::Null);
                let (code, out) = f(&path, &v);
                log.lock().expect("log").push((path, v));
                let t = out.to_string();
                let _ = write!(r.get_mut(), "HTTP/1.1 {code} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{t}", t.len());
            }
        });
        (at, heard)
    }

    #[test]
    fn a_server_tells_us_about_itself() {
        let (url, _) = serve(|p, _| match p {
            "/v1/models" => (200, json!({ "data": [{ "id": "rust-7b", "meta": { "n_ctx_train": 32768 } }] })),
            "/props" => (200, json!({ "chat_template": "{% for m in messages %}", "default_generation_settings": { "n_ctx": 16384, "params": { "temperature": 0.7, "top_k": 20, "min_p": 0.1 } } })),
            _ => (404, json!({})),
        });
        let a = inspect(&url, "").expect("it answers");
        assert_eq!((a.model.as_str(), a.context), ("rust-7b", 16384));
        assert!(a.template.starts_with("{%") && a.sampling.contains(&("top_k".into(), 20.0)));
        assert!(inspect("http://127.0.0.1:9/v1", "").is_err());
    }

    #[test]
    fn words_thoughts_and_deeds() {
        const T: &[Tool] = &[Tool { name: "go", about: "walk somewhere", args: &[("place", "text", "where to"), ("pace", "walk|run", "optional, how fast")] }];
        let (url, heard) = serve(|_, b| {
            if b.get("top_k").is_some() {
                return (400, json!({ "error": { "message": "unknown field top_k" } }));
            }
            (200, json!({ "choices": [{ "message": { "content": "<think>rain again</think>I'm off.", "tool_calls": [{ "id": "a1", "function": { "name": "go", "arguments": "{\"place\":\"the well\"}" } }] } }], "usage": { "prompt_tokens": 40, "completion_tokens": 9 } }))
        });
        let d = Dial { url, think: 2, ..Default::default() };
        let r = chat(&d, &[Turn::new(Who::System, "You are Wren."), Turn::new(Who::User, "Well?")], &[&T[0]], 5).expect("an answer");
        assert_eq!((r.text.as_str(), r.thought.as_str()), ("I'm off.", "rain again"));
        assert_eq!((r.calls[0].name.as_str(), r.calls[0].args["place"].as_str()), ("go", Some("the well")));
        // it was refused once, then asked more simply
        let h = heard.lock().expect("log");
        assert_eq!(h.len(), 2);
        assert_eq!(h[1].1["tools"][0]["function"]["parameters"]["required"], json!(["place"]));
        let v = read(&json!({ "choices": [{ "message": { "content": "Right.<tool_call>{\"name\":\"go\",\"arguments\":{\"place\":\"home\"}}</tool_call>" } }] })).expect("read");
        assert_eq!((v.text.as_str(), v.calls.len()), ("Right.", 1));
    }
}
