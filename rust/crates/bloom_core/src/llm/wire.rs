//! Talking to a server that speaks the OpenAI chat protocol.
//!
//! What a server is willing to say about itself differs: llama.cpp answers at `/props`,
//! vLLM and LM Studio put a context length in the model list, Ollama has `/api/show`.
//! Each is tried; whatever is learned is kept.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::io::Read;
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
    /// it had not finished when it had to stop
    pub cut: bool,
}

/// A tool as the model is told of it: name, what it is for, and its arguments as
/// `name: kind - meaning`; kinds are `text number yes list` or a list of choices `a|b|c`.
pub struct Tool {
    pub name: &'static str,
    pub about: &'static str,
    pub args: &'static [(&'static str, &'static str, &'static str)],
}
impl Tool {
    /// How much there is to read about it.
    pub fn size(&self) -> usize {
        // (what is written round every one of them, and round every argument)
        100 + self.name.len() + self.about.len() + self.args.iter().map(|a| a.0.len() * 2 + if a.1.contains('|') { a.1.len() + a.1.matches('|').count() * 2 + 10 } else { 0 } + a.2.len() + 44).sum::<usize>()
    }
    fn wire(&self) -> Value {
        let mut props = Map::new();
        for (n, kind, about) in self.args {
            let v = match *kind {
                "text" => json!({ "type": "string", "description": about }),
                "number" => json!({ "type": "number", "description": about }),
                "yes" => json!({ "type": "boolean", "description": about }),
                "list" => json!({ "type": "array", "items": { "type": "string" }, "description": about }),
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
/// No answer is longer than this, whatever the server thinks.
const MOST: u64 = 4 << 20;

/// What went wrong, in one line.
fn plain(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, r) => {
            let mut b = String::new();
            let _ = r.into_reader().take(64 << 10).read_to_string(&mut b);
            let why = serde_json::from_str::<Value>(&b).ok().and_then(|v| v["error"]["message"].as_str().or(v["error"].as_str()).or(v["message"].as_str()).map(str::to_string)).unwrap_or(b);
            let why = one_line(&why, 180);
            format!("The server answered {code}{}{why}", if why.is_empty() { "" } else { ": " })
        }
        ureq::Error::Transport(t) => {
            let s = t.to_string();
            if s.contains("timed out") { "It took too long to answer.".into() } else if s.contains("closed before") || s.contains("reset") || s.contains("Unexpected EOF") { "The answer broke off.".into() } else { format!("Nobody answers there ({}).", t.kind()) }
        }
    }
}
/// For a screen with room for one.
pub fn one_line(s: &str, most: usize) -> String {
    let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() <= most { t } else { t.chars().take(most.saturating_sub(3)).collect::<String>() + "..." }
}
/// Read an answer to its end, or as far as anybody could be asked to.
fn body(r: ureq::Response) -> Result<Value, String> {
    let mut b = vec![];
    if let Err(e) = r.into_reader().take(MOST + 1).read_to_end(&mut b) {
        return Err(if matches!(e.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock) { "It took too long to answer.".into() } else { "The answer broke off.".into() });
    }
    if b.len() as u64 > MOST {
        return Err("The answer went on and on.".into());
    }
    serde_json::from_slice(&b).map_err(|_| "The answer made no sense.".to_string())
}

/// The first object or list in a piece of text, whatever is wrapped round it, and as much of it as there is: commas too
/// many are dropped, and if it was cut off, what had been said by then is kept.
pub fn object(t: &str) -> Option<Value> {
    let a = t.find(['{', '['])?;
    whole_of(&t[a..]).map(|x| x.0)
}
/// Every one there is, one after the other.
pub fn objects(t: &str) -> Vec<Value> {
    let (mut v, mut t) = (vec![], t);
    while let Some(a) = t.find('{') {
        let Some((o, n)) = whole_of(&t[a..]) else { break };
        v.push(o);
        t = &t[(a + n.max(1)).min(t.len())..];
        if v.len() > 60 {
            break;
        }
    }
    v
}
/// And how much of the text it took.
fn whole_of(s: &str) -> Option<(Value, usize)> {
    let mut it = serde_json::Deserializer::from_str(s).into_iter::<Value>();
    if let Some(Ok(v)) = it.next() {
        return Some((v, it.byte_offset()));
    }
    let mut o = String::with_capacity(s.len());
    let (mut open, mut text, mut esc): (Vec<char>, bool, bool) = (vec![], false, false);
    // wherever it could have stopped and still have been whole
    let mut cuts: Vec<(usize, Vec<char>)> = vec![];
    let tidy = |w: String| serde_json::from_str::<Value>(&w).ok();
    let back = |o: &str, cuts: &[(usize, Vec<char>)]| cuts.iter().rev().filter(|c| c.0 <= o.len()).take(80).find_map(|(n, st)| tidy(o.get(..*n)?.chars().chain(st.iter().rev().copied()).collect()));
    for (i, c) in s.char_indices() {
        if text {
            match c {
                _ if esc => { esc = false; o.push(c) }
                '\\' => { esc = true; o.push(c) }
                '"' => { text = false; o.push(c) }
                '\n' => o.push_str("\\n"),
                '\t' => o.push_str("\\t"),
                c if (c as u32) < 32 => {}
                c => o.push(c),
            }
            continue;
        }
        match c {
            '"' => { text = true; o.push(c) }
            '{' => { open.push('}'); o.push(c) }
            '[' => { open.push(']'); o.push(c) }
            '}' | ']' => {
                // a comma too many is the commonest slip
                while o.ends_with(|c: char| c.is_whitespace() || c == ',') { o.pop(); }
                open.pop();
                o.push(c);
                if open.is_empty() {
                    return tidy(o.clone()).or_else(|| back(&o, &cuts)).map(|v| (v, i + 1));
                }
            }
            ',' => { cuts.push((o.len(), open.clone())); o.push(c) }
            c => o.push(c),
        }
    }
    // it was cut off: shut whatever is open
    let mut w = o.clone();
    if esc { w.pop(); }
    if text { w.push('"') }
    w.extend(open.iter().rev());
    tidy(w).or_else(|| back(&o, &cuts)).map(|v| (v, s.len()))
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
    let post = |b: &Value| sign(agent(secs).post(&url), &d.key).send_json(b.clone());
    let send = |b: &Value| match post(b) {
        // (somebody has tripped over the wire: that happens once in a while on a long one, and it is asked again. Who takes too long is not)
        Err(ureq::Error::Transport(t)) if matches!(t.kind(), ureq::ErrorKind::Io) && !t.to_string().contains("timed out") => {
            std::thread::sleep(Duration::from_millis(300));
            post(b)
        }
        r => r,
    };
    let words = |b: &mut Value| {
        // there are those who want to hear nothing of tools: they are told of them in words
        let m = b.as_object_mut().expect("made above");
        m.remove("tools");
        m.remove("tool_choice");
        m.insert("messages".into(), super::calls::in_words(turns, tools).iter().map(Turn::wire).collect());
    };
    let whom = format!("{} {}", d.url, d.model);
    if !tools.is_empty() && WORDY.lock().contains(&whom) {
        words(&mut b);
    }
    let r = match send(&b) {
        // strict servers refuse what they do not know: ask again in the plainest terms
        Err(ureq::Error::Status(400 | 422 | 500 | 501, r)) => {
            let mut why = String::new();
            let _ = r.into_reader().take(16 << 10).read_to_string(&mut why);
            let why = why.to_lowercase();
            for k in ["top_k", "min_p", "repeat_penalty", "repetition_penalty", "chat_template_kwargs", "reasoning_effort"] {
                b.as_object_mut().expect("made above").remove(k);
            }
            let shy = !b["tools"].is_null();
            // (it may have said what it was)
            if shy && ["tool", "function", "jinja", "template"].iter().any(|w| why.contains(w)) {
                words(&mut b);
                let r = send(&b);
                if r.is_ok() {
                    WORDY.lock().push(whom);
                }
                r
            } else {
                match send(&b) {
                    Err(ureq::Error::Status(400 | 422 | 500 | 501, _)) if shy => {
                        words(&mut b);
                        let r = send(&b);
                        if r.is_ok() {
                            WORDY.lock().push(whom);
                        }
                        r
                    }
                    r => r,
                }
            }
        }
        r => r,
    };
    let mut r = read(&body(r.map_err(plain)?)?)?;
    // and others write their calls out as if they were an answer
    let (text, calls) = super::calls::written(&r.text, if r.calls.is_empty() { tools } else { &[] });
    r.text = text;
    r.calls.extend(calls);
    Ok(r)
}
/// Servers, and models, that have been found to want to hear nothing of tools.
static WORDY: parking_lot::Mutex<Vec<String>> = parking_lot::Mutex::new(vec![]);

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
    } else if let Some(a) = text.find("<think>") {
        // (stopped in the middle of it: then nothing has been said yet)
        thought = text[a + 7..].trim().to_string();
        text.truncate(a);
    }
    let calls: Vec<Call> = m["tool_calls"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(i, c)| {
            let f = &c["function"];
            let args = match &f["arguments"] { Value::String(s) => object(s).unwrap_or(json!({})), o => o.clone() };
            Some(Call { id: c["id"].as_str().map_or(format!("call_{i}"), str::to_string), name: f["name"].as_str()?.to_string(), args })
        })
        .collect();
    let u = &v["usage"];
    let cut = v["choices"][0]["finish_reason"] == "length";
    Ok(Reply { text: text.trim().to_string(), thought, calls, cut, used: (u["prompt_tokens"].as_u64().unwrap_or(0) as u32, u["completion_tokens"].as_u64().unwrap_or(0) as u32) })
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
    let get = |u: String| -> Result<Value, String> { body(sign(agent(8).get(&u), key).call().map_err(plain)?) };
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
            if let Ok(v) = body(r) {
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
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// How a stand-in server may answer.
    pub enum Answer {
        Said(u16, Value),
        /// these very bytes, and then it hangs up
        Bytes(Vec<u8>),
        /// after so long
        Late(Duration, Value),
        /// never
        Mute,
    }

    /// A stand-in server: answers each request with what `f` makes of its path and body.
    pub fn serve(f: impl Fn(&str, &Value) -> (u16, Value) + Send + Sync + 'static) -> (String, Arc<Mutex<Vec<(String, Value)>>>) {
        serve_ill(move |p, v| { let (c, a) = f(p, v); Answer::Said(c, a) })
    }
    /// The same, with bad manners if need be.
    pub fn serve_ill(f: impl Fn(&str, &Value) -> Answer + Send + Sync + 'static) -> (String, Arc<Mutex<Vec<(String, Value)>>>) {
        let l = TcpListener::bind("127.0.0.1:0").expect("a port");
        let at = format!("http://{}/v1", l.local_addr().expect("bound"));
        let heard: Arc<Mutex<Vec<(String, Value)>>> = Arc::default();
        let log = heard.clone();
        let f = Arc::new(f);
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                let (f, log) = (f.clone(), log.clone());
                std::thread::spawn(move || {
                    let mut r = BufReader::new(s);
                    let mut line = String::new();
                    if r.read_line(&mut line).unwrap_or(0) == 0 {
                        return;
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
                    let a = f(&path, &v);
                    log.lock().expect("log").push((path, v));
                    let (code, out) = match a {
                        Answer::Said(c, v) => (c, v),
                        Answer::Late(d, v) => { std::thread::sleep(d); (200, v) }
                        Answer::Mute => { std::thread::sleep(Duration::from_secs(600)); return }
                        Answer::Bytes(b) => { let _ = r.get_mut().write_all(&b); return }
                    };
                    let t = out.to_string();
                    let _ = write!(r.get_mut(), "HTTP/1.1 {code} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{t}", t.len());
                });
            }
        });
        (at, heard)
    }
    /// What a server sends back when somebody has spoken.
    pub fn spoken(text: &str) -> Value {
        json!({ "choices": [{ "message": { "role": "assistant", "content": text } }], "usage": { "prompt_tokens": 900, "completion_tokens": 60 } })
    }

    #[test]
    fn bad_manners_are_told_in_one_line() {
        let ask = |a: fn() -> Answer, secs: u64| {
            let (url, _) = serve_ill(move |_, _| a());
            let t = std::time::Instant::now();
            let r = chat(&Dial { url, ..Default::default() }, &[Turn::new(Who::User, "Well?")], &[], secs);
            assert!(t.elapsed().as_secs() < secs + 4, "waited too long");
            let e = r.expect_err("it could not have been understood");
            assert!(!e.contains('\n') && e.len() < 260, "{e}");
            e
        };
        assert!(ask(|| Answer::Said(500, json!({ "error": { "message": "out of\nmemory" } })), 4).contains("500: out of memory"));
        assert!(ask(|| Answer::Said(200, json!({ "choices": [] })), 4).contains("empty"));
        assert!(ask(|| Answer::Said(200, Value::String("no".into())), 4).contains("empty"));
        assert_eq!(ask(|| Answer::Bytes(b"HTTP/1.1 200 OK\r\nContent-Length: 900\r\n\r\n{\"choices\": [{\"mess".to_vec()), 4), "The answer broke off.");
        assert_eq!(ask(|| Answer::Bytes(b"HTTP/1.1 200 OK\r\nContent-Length: 12\r\n\r\n<html>hello.".to_vec()), 4), "The answer made no sense.");
        assert!(ask(|| Answer::Bytes(b"what do you want\r\n\r\n".to_vec()), 4).starts_with("Nobody answers there"));
        assert_eq!(ask(|| Answer::Mute, 1), "It took too long to answer.");
        assert_eq!(ask(|| Answer::Said(200, spoken(&"no ".repeat(1_600_000))), 20), "The answer went on and on.");
    }

    #[test]
    fn what_was_meant_is_got_out_of_it() {
        let v = object("Here you are:\n```json\n{\"a\": [1, 2,], \"b\": \"two\nlines\",}\n``` Anything else?").expect("mended");
        assert_eq!(v, json!({ "a": [1, 2], "b": "two\nlines" }));
        // cut off in the middle of a word, of a name, of a list
        assert_eq!(object("{\"a\": \"the end of the wor"), Some(json!({ "a": "the end of the wor" })));
        assert_eq!(object("{\"a\": 1, \"b\": {\"c\": [1, 2, 3], \"d"), Some(json!({ "a": 1, "b": { "c": [1, 2, 3] } })));
        assert_eq!(objects("{\"a\":1}\n{\"a\":2} and {\"a\":3").len(), 3);
        assert!(object("I would rather not.").is_none() && object("{{{").is_none());
        // blanks and commas where none belong: whatever comes of it, one gets over it
        assert_eq!(object("{\"a\": 1, \"b\": foo\n  ,\n}"), Some(json!({ "a": 1 })));
        assert_eq!(object("{\"a\": 1, \"b\": foo  ,}"), Some(json!({ "a": 1 })));
        let _ = object("{'a': 1,,,}");
        // what was only thought is not said, even if it was thinking when it was stopped
        let (url, _) = serve(|_, _| (200, spoken("<think>Okay, the traveller asks me for the way to the")));
        let r = chat(&Dial { url, ..Default::default() }, &[Turn::new(Who::User, "Which way?")], &[], 5).expect("an answer");
        assert_eq!((r.text.as_str(), r.thought.starts_with("Okay, the traveller")), ("", true));
        // written out as if it were an answer
        const T: &[Tool] = &[Tool { name: "go", about: "walk somewhere", args: &[("place", "text", "where to"), ("with", "list", "whom to take")] }];
        let (url, heard) = serve(|_, _| (200, spoken("I will. {\"name\": \"go\", \"arguments\": {\"place\": \"the well\"}} {\"name\": \"fly\"}")));
        let r = chat(&Dial { url, ..Default::default() }, &[Turn::new(Who::User, "Well?")], &[&T[0]], 5).expect("an answer");
        assert_eq!((r.text.as_str(), r.calls.len(), r.calls[0].args["place"].as_str()), ("I will.", 1, Some("the well")));
        assert_eq!(heard.lock().expect("log")[0].1["tools"][0]["function"]["parameters"]["properties"]["with"]["type"], "array");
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
    }
}
