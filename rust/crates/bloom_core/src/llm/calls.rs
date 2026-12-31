//! Tool calls that came written out.
//!
//! A server that knows its model hands over what the model has called for in a place of its own. Many do not, and many a model writes its calls down in
//! whatever way it was taught: a line of JSON, a tag, a line of Python, a box of XML. All of it means the same, and all of it is read here ([`written`]), by
//! one rule: it is a call if it names a tool that was in hand. What is left over is what was said.
//!
//! And there are servers, and models, that want to hear nothing of tools at all, and answer that with an error. Those are told of them in words, at the end of
//! what they are told anyway, and shown one line of how to write a call ([`described`], [`in_words`]); and what they write is read by the same rule.

use super::wire::{object, one_line, Call, Tool, Turn, Who};
use serde_json::{json, Map, Value};

/// How a call is to be written by whoever has never been taught: the mark at the beginning of the line.
const MARK: &str = ">>";

/// Marks that a model puts round its own turns, and that nobody was meant to see.
const TOKENS: &[&str] = &[
    "<|eot_id|>", "<|eom_id|>", "<|im_end|>", "<|im_start|>", "<|end|>", "<|endoftext|>", "<|end_of_text|>", "<|assistant|>", "<|user|>", "<|python_tag|>", "<end_of_turn>", "<start_of_turn>model", "<start_of_turn>", "</s>", "<s>", "[/INST]", "[INST]", "<|eot|>", "<|return|>", "<｜end▁of▁sentence｜>", "[TOOL_CALLS]", "[/TOOL_CALLS]", "<|tool_call_end|>", "<|tool_call_start|>",
];

/// What was said, without the marks, and what was called for in it.
pub fn written(text: &str, tools: &[&Tool]) -> (String, Vec<Call>) {
    let mut t = text.to_string();
    let mut v: Vec<(String, Value)> = vec![];
    let mine = |n: &str| { let n = plain(n); tools.iter().find(|t| t.name == n).map(|t| t.name.to_string()).or_else(|| super::agent::deeds::known_as(&n, tools)) };
    if !tools.is_empty() {
        boxes(&mut t, &mine, &mut v);
        seps(&mut t, &mine, &mut v);
        marked(&mut t, &mine, &mut v);
        react(&mut t, &mine, &mut v);
        if v.is_empty() && t.contains('{') {
            loose(&mut t, &mine, &mut v);
        }
        if v.is_empty() {
            python(&mut t, &mine, tools, &mut v);
        }
    }
    for k in TOKENS {
        t = t.replace(k, "");
    }
    // (an empty box is left standing where a call was)
    let mut s = t.trim().to_string();
    for (a, b) in [("```json", "```"), ("```tool_code", "```"), ("```tool_call", "```"), ("```python", "```"), ("```", "```")] {
        while let Some(i) = s.find(a) {
            let rest = &s[i + a.len()..];
            match rest.find(b) {
                Some(j) if rest[..j].trim().is_empty() || !v.is_empty() && rest[..j].trim().len() < 3 => s.replace_range(i..i + a.len() + j + b.len(), ""),
                None if rest.trim().is_empty() => s.truncate(i),
                _ => break,
            }
        }
    }
    let calls = v.into_iter().enumerate().map(|(i, (name, args))| Call { id: format!("call_{i}"), name, args }).collect();
    (s.trim().to_string(), calls)
}
fn plain(n: &str) -> String {
    n.trim().trim_matches(['"', '\'', '`']).trim_start_matches("functions.").trim_start_matches("default_api.").trim_start_matches("tools.").trim().to_string()
}
fn args_of(o: &Value) -> Value {
    let a = ["arguments", "parameters", "args", "input", "action_input"].iter().map(|k| &o[*k]).find(|a| !a.is_null()).cloned().unwrap_or(json!({}));
    match a { Value::String(s) => object(&s).unwrap_or(json!({})), a => a }
}
fn name_of(o: &Value) -> Option<String> {
    let o = if o["function"].is_object() { &o["function"] } else { o };
    ["name", "tool", "tool_name", "function", "action", "function_name"].iter().find_map(|k| o[*k].as_str()).map(str::to_string)
}
type Mine<'a> = &'a dyn Fn(&str) -> Option<String>;

/// `<tool_call>{...}</tool_call>`, `<function=go><parameter=what>eat</parameter></function>`, `<invoke name="go">...`: whatever stands in a box.
fn boxes(t: &mut String, mine: Mine, v: &mut Vec<(String, Value)>) {
    for (a, b) in [("<tool_call>", "</tool_call>"), ("<tools>", "</tools>"), ("<function_call>", "</function_call>"), ("<functioncall>", "</functioncall>"), ("<|tool_call|>", "<|/tool_call|>")] {
        while let Some(i) = t.find(a) {
            let j = t[i..].find(b).map_or(t.len(), |k| i + k);
            let inside = t[i + a.len()..j].to_string();
            if inside.contains("<function=") || inside.contains("<parameter") || inside.contains("<arg_key>") {
                xml(&inside, mine, v);
            } else {
                let all = super::wire::objects(&inside);
                for o in all {
                    if let Some(n) = name_of(&o).and_then(|n| mine(&n)) {
                        let f = if o["function"].is_object() { o["function"].clone() } else { o };
                        v.push((n, args_of(&f)));
                    }
                }
            }
            t.replace_range(i..(j + b.len()).min(t.len()), "");
        }
    }
    // (and the same without a box round the box)
    while let Some(i) = t.find("<function=").or_else(|| t.find("<invoke name=")) {
        let end = ["</function>", "</invoke>"].iter().filter_map(|e| t[i..].find(e).map(|k| i + k + e.len())).min().unwrap_or(t.len());
        let inside = t[i..end].to_string();
        let had = v.len();
        xml(&inside, mine, v);
        t.replace_range(i..end, "");
        if v.len() == had && end == t.len() {
            break;
        }
    }
    for k in ["<function_calls>", "</function_calls>", "<tool_calls>", "</tool_calls>"] {
        *t = t.replace(k, "");
    }
}
/// `<function=NAME>` or `<invoke name="NAME">` or `NAME\n<arg_key>`, and what goes into it, each in a tag.
fn xml(t: &str, mine: Mine, v: &mut Vec<(String, Value)>) {
    let between = |s: &str, a: &str, b: &[char]| -> Option<String> { let i = s.find(a)? + a.len(); let r = &s[i..]; Some(r[..r.find(b).unwrap_or(r.len())].trim_matches(['"', '\'', ' ']).to_string()) };
    let name = between(t, "<function=", &['>', '\n']).or_else(|| between(t, "<invoke name=", &['>', '\n'])).or_else(|| t.trim().lines().next().map(|l| l.split('<').next().unwrap_or("").trim().to_string()));
    let Some(n) = name.and_then(|n| mine(&n)) else { return };
    let mut m = Map::new();
    let mut rest = t;
    // <parameter=what>eat</parameter>, <parameter name="what">eat</parameter>
    while let Some(i) = rest.find("<parameter") {
        let r = &rest[i + 10..];
        let Some(g) = r.find('>') else { break };
        let k = r[..g].trim().trim_start_matches("name").trim_start_matches(['=', ' ']).trim_matches(['"', '\'']).split(['"', '\'']).next().unwrap_or("").to_string();
        let e = r[g + 1..].find("</parameter>").map_or(r.len(), |e| g + 1 + e);
        m.insert(k, value(&r[g + 1..e]));
        rest = &r[(e + 12).min(r.len())..];
    }
    // <arg_key>what</arg_key><arg_value>eat</arg_value>
    while let Some(i) = rest.find("<arg_key>") {
        let r = &rest[i + 9..];
        let Some(e) = r.find("</arg_key>") else { break };
        let k = r[..e].trim().to_string();
        let Some(a) = r.find("<arg_value>") else { break };
        let z = r[a..].find("</arg_value>").map_or(r.len(), |z| a + z);
        m.insert(k, value(&r[a + 11..z]));
        rest = &r[(z + 12).min(r.len())..];
    }
    if m.is_empty() {
        // (or the whole of it is one piece of JSON inside the tag)
        if let Some(o) = object(&t[t.find('>').map_or(0, |i| i + 1)..]).filter(|o| o.is_object()) {
            v.push((n, o));
            return;
        }
    }
    v.push((n, Value::Object(m)));
}
/// A number is a number, a list is a list, and everything else is a piece of text.
fn value(t: &str) -> Value {
    let t = t.trim();
    match serde_json::from_str::<Value>(t) { Ok(v) if !v.is_null() => v, _ => json!(t.trim_matches(['"', '\''])) }
}
/// The name before a mark, and the JSON after it.
fn seps(t: &mut String, mine: Mine, v: &mut Vec<(String, Value)>) {
    for sep in ["<｜tool▁sep｜>", "<|tool_sep|>"] {
        while let Some(i) = t.find(sep) {
            let rest = t[i + sep.len()..].to_string();
            let n = rest.lines().next().unwrap_or("").split(['{', '`']).next().unwrap_or("").trim().to_string();
            let end = ["<｜tool▁call▁end｜>", "<|tool_call_end|>", "<｜tool▁calls▁end｜>"].iter().filter_map(|e| rest.find(e).map(|k| k + e.len())).min().unwrap_or(rest.len());
            if let (Some(n), Some(a)) = (mine(&n), object(&rest[..end])) {
                v.push((n, a));
            }
            let from = t[..i].rfind("<｜tool▁call").or_else(|| t[..i].rfind("<|tool_call")).unwrap_or(i);
            t.replace_range(from..i + sep.len() + end, "");
        }
    }
    for k in ["<｜tool▁calls▁begin｜>", "<｜tool▁calls▁end｜>", "<｜tool▁call▁begin｜>", "<｜tool▁call▁end｜>"] {
        *t = t.replace(k, "");
    }
}
/// `>> go {"what": "eat"}`, as those are told to write it who have to be told; and `>> go(what: eat, place: home)`.
fn marked(t: &mut String, mine: Mine, v: &mut Vec<(String, Value)>) {
    let mut keep = vec![];
    let lines: Vec<&str> = t.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i].trim().trim_start_matches(['*', '`', '-', ' ']);
        let Some(r) = l.strip_prefix(MARK) else { keep.push(lines[i].to_string()); i += 1; continue };
        let r = r.trim();
        let n: String = r.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        let Some(name) = mine(&n) else { keep.push(lines[i].to_string()); i += 1; continue };
        let rest = r[n.len()..].trim().to_string();
        // (a brace that is opened on this line may be shut on another)
        let mut all = rest.clone();
        while all.contains('{') && all.matches('{').count() > all.matches('}').count() && i + 1 < lines.len() {
            i += 1;
            all.push('\n');
            all.push_str(lines[i]);
        }
        let a = if all.contains('{') { object(&all).unwrap_or(json!({})) } else { pairs(all.trim_end_matches(['*', '`', ' ']).trim_start_matches('(').trim_end_matches(')')) };
        v.push((name, a));
        i += 1;
    }
    if keep.len() < lines.len() {
        *t = keep.join("\n");
    }
}
/// `Action: go` and under it `Action Input: {...}`.
fn react(t: &mut String, mine: Mine, v: &mut Vec<(String, Value)>) {
    let l = t.to_lowercase();
    let (Some(i), Some(j)) = (l.find("action:"), l.find("action input:")) else { return };
    if j < i || !t.is_char_boundary(i) || !t.is_char_boundary(j) || l.len() != t.len() {
        return;
    }
    let n = t[i + 7..j].trim().to_string();
    let Some(name) = mine(&n) else { return };
    let rest = &t[j + 13..];
    let a = object(rest).unwrap_or_else(|| pairs(rest.lines().next().unwrap_or("")));
    v.push((name, a));
    let said = t[..i].replace("Thought:", "").trim().to_string();
    *t = said;
}
/// JSON that stands about in the middle of what was said.
fn loose(t: &mut String, mine: Mine, v: &mut Vec<(String, Value)>) {
    let all = super::wire::objects(t);
    for o in all {
        // (some put the name outside, as the only key: {"go": {"what": "eat"}})
        if let Some(n) = name_of(&o).and_then(|n| mine(&n)) {
            let f = if o["function"].is_object() { o["function"].clone() } else { o };
            v.push((n, args_of(&f)));
        } else if let Some((k, a)) = o.as_object().filter(|m| m.len() == 1).and_then(|m| m.iter().next()) {
            if let (Some(n), true) = (mine(k), a.is_object()) {
                v.push((n, a.clone()));
            }
        }
    }
    if !v.is_empty() {
        let i = t.find(['{', '[']).unwrap_or(0);
        *t = t[..i].trim().trim_end_matches("```json").trim_end_matches("```").trim().to_string();
    }
}
/// `go(what="eat", place="home")`, by itself or in a list: only for a tool that was in hand, and only where nothing else is on the line but calls.
fn python(t: &mut String, mine: Mine, tools: &[&Tool], v: &mut Vec<(String, Value)>) {
    let mut keep = vec![];
    for l in t.lines() {
        let s = l.trim().trim_matches(['`', ' ']).trim_start_matches("tool_code").trim();
        let s = s.trim_start_matches('[').trim_end_matches(']');
        let head: String = s.chars().take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '.')).collect();
        if s[head.len()..].starts_with('(') && mine(&head).is_some() {
            let mut rest = s;
            while let Some(p) = rest.find('(') {
                let n = rest[..p].trim().trim_start_matches([',', ' ', ';']).trim_start_matches("print").trim().to_string();
                let end = shut(&rest[p..]).map_or(rest.len(), |e| p + e);
                if let Some(name) = mine(&n) {
                    let inside = &rest[p + 1..end.min(rest.len())];
                    let mut a = pairs(inside);
                    // (without names, in the order in which they were told of)
                    if a.as_object().is_some_and(|m| m.is_empty()) && !inside.trim().is_empty() {
                        if let Some(t) = tools.iter().find(|t| t.name == name) {
                            for (k, x) in t.args.iter().zip(split(inside)) { a[k.0] = value(&x); }
                        }
                    }
                    v.push((name, a));
                }
                rest = rest.get(end + 1..).unwrap_or("");
            }
        } else {
            keep.push(l);
        }
    }
    if !v.is_empty() {
        *t = keep.join("\n");
    }
}
/// Where the bracket that opens at the beginning is shut.
fn shut(t: &str) -> Option<usize> {
    let (mut n, mut q): (i32, Option<char>) = (0, None);
    let mut esc = false;
    for (i, c) in t.char_indices() {
        if let Some(e) = q {
            if esc { esc = false } else if c == '\\' { esc = true } else if c == e { q = None }
            continue;
        }
        match c { '"' => q = Some(c), '\'' if t[..i].ends_with(['=', '(', ',', ' ', '[', ':']) => q = Some(c), '(' | '[' | '{' => n += 1, ')' | ']' | '}' => { n -= 1; if n == 0 { return Some(i) } } _ => {} }
    }
    None
}
/// Things with commas between them, but not the commas inside of them.
fn split(t: &str) -> Vec<String> {
    let (mut v, mut n, mut q, mut from): (Vec<String>, i32, Option<char>, usize) = (vec![], 0, None, 0);
    for (i, c) in t.char_indices() {
        match q {
            Some(e) => if c == e { q = None },
            None => match c { '"' => q = Some(c), '\'' if t[..i].trim_end().ends_with(['=', ':', ',', '[']) || t[..i].trim().is_empty() => q = Some(c), '(' | '[' | '{' => n += 1, ')' | ']' | '}' => n -= 1, ',' if n == 0 => { v.push(t[from..i].trim().to_string()); from = i + 1; } _ => {} },
        }
    }
    v.push(t[from..].trim().to_string());
    v.retain(|x| !x.is_empty());
    v
}
/// `what="eat", hour=19` and `what: eat, hour: 19`.
fn pairs(t: &str) -> Value {
    let mut m = Map::new();
    for p in split(t) {
        let i = p.find(['=', ':']).filter(|i| p[..*i].trim().trim_matches(['"', '\'']).chars().all(|c| c.is_alphanumeric() || c == '_') && *i > 0);
        if let Some(i) = i {
            m.insert(p[..i].trim().trim_matches(['"', '\'']).to_string(), value(&p[i + 1..]));
        }
    }
    Value::Object(m)
}

// ------------------------------------------------------------------------------------------------ for those who are told in words

/// The tools, in words, and how to call for one.
pub fn described(tools: &[&Tool]) -> String {
    let mut o = format!("\n\nTo do something, write a line that begins with {MARK} and has the name of the tool and what goes into it, like this:\n{MARK} go {{\"what\": \"eat\", \"place\": \"home\", \"why\": \"hungry\"}}\nOne line for each thing you do; what you say or think stands on lines of its own. You can do this, and nothing else:");
    for t in tools {
        let args = t.args.iter().map(|(n, k, d)| {
            let kind = match *k { "text" => "", "number" => "a number; ", "yes" => "true or false; ", "list" => "a list; ", l => l };
            let sep = if k.contains('|') { "; " } else { "" };
            format!("{n} ({kind}{sep}{d})")
        }).collect::<Vec<_>>().join(", ");
        o += &format!("\n- {}: {} {}", t.name, t.about, if args.is_empty() { "Nothing goes into it: {}".to_string() } else { format!("Goes into it: {args}") });
    }
    o
}
/// A conversation in which there were tools, for a server that does not want to hear of any.
pub fn in_words(turns: &[Turn], tools: &[&Tool]) -> Vec<Turn> {
    let mut v: Vec<Turn> = vec![];
    for t in turns {
        let (role, text) = match t.role {
            Who::System => (Who::System, if v.is_empty() && !tools.is_empty() { format!("{}{}", t.content, described(tools)) } else { t.content.clone() }),
            Who::Assistant => {
                let c = t.calls.iter().map(|c| format!("{MARK} {} {}", c.name, c.args)).collect::<Vec<_>>().join("\n");
                (Who::Assistant, [t.content.trim(), &c].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join("\n"))
            }
            Who::Tool => (Who::User, format!("(What came of it: {})", one_line(&t.content, 1200))),
            Who::User => (Who::User, t.content.clone()),
        };
        match v.last_mut().filter(|l| l.role == role && role != Who::System) {
            Some(l) => { l.content += "\n"; l.content += &text; }
            None => v.push(Turn::new(role, text)),
        }
    }
    // (whoever is asked has to be asked something)
    if v.last().is_some_and(|l| l.role == Who::Assistant) {
        v.push(Turn::new(Who::User, "(Go on.)"));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::super::tools::{GO, REMEMBER, SAY};
    use super::*;

    const KIT: [&Tool; 3] = [&GO, &SAY, &REMEMBER];

    /// Everybody writes it down as they were taught, and it is the same call.
    #[test]
    fn in_every_hand() {
        for (who, t, said) in [
            ("a tag", "Time to eat.\n<tool_call>\n{\"name\": \"go\", \"arguments\": {\"what\": \"eat\", \"place\": \"home\"}}\n</tool_call>", "Time to eat."),
            ("bare", "{\"name\": \"go\", \"parameters\": {\"what\": \"eat\", \"place\": \"home\"}}<|eot_id|>", ""),
            ("a python tag", "<|python_tag|>{\"type\": \"function\", \"name\": \"go\", \"parameters\": {\"what\": \"eat\", \"place\": \"home\"}}", ""),
            ("a list", "[TOOL_CALLS][{\"name\": \"go\", \"arguments\": {\"what\": \"eat\", \"place\": \"home\"}}]</s>", ""),
            ("xml", "I am off.\n<tool_call>\n<function=go>\n<parameter=what>\neat\n</parameter>\n<parameter=place>\nhome\n</parameter>\n</function>\n</tool_call>", "I am off."),
            ("invoked", "<function_calls>\n<invoke name=\"go\">\n<parameter name=\"what\">eat</parameter>\n<parameter name=\"place\">home</parameter>\n</invoke>\n</function_calls>", ""),
            ("keys", "<tool_call>go\n<arg_key>what</arg_key>\n<arg_value>eat</arg_value>\n<arg_key>place</arg_key>\n<arg_value>home</arg_value>\n</tool_call>", ""),
            ("a mark between", "<｜tool▁calls▁begin｜><｜tool▁call▁begin｜>function<｜tool▁sep｜>go\n```json\n{\"what\": \"eat\", \"place\": \"home\"}\n```<｜tool▁call▁end｜><｜tool▁calls▁end｜>", ""),
            ("python", "[go(what=\"eat\", place='home')]", ""),
            ("python in a box", "```tool_code\ngo(what=\"eat\", place=\"home\")\n```", ""),
            ("as they were told", "I could eat.\n>> go {\"what\": \"eat\", \"place\": \"home\"}", "I could eat."),
            ("as they were told, nearly", "**>> go(what: eat, place: home)**", ""),
            ("by the book", "Thought: I am hungry.\nAction: go\nAction Input: {\"what\": \"eat\", \"place\": \"home\"}", "I am hungry."),
            ("with the name outside", "Off I go. {\"go\": {\"what\": \"eat\", \"place\": \"home\"}}", "Off I go."),
            ("in a function", "{\"type\": \"function\", \"function\": {\"name\": \"go\", \"arguments\": \"{\\\"what\\\": \\\"eat\\\", \\\"place\\\": \\\"home\\\"}\"}}", ""),
        ] {
            let (s, v) = written(t, &KIT);
            assert_eq!(v.len(), 1, "{who}: {v:?} out of {t}");
            assert!(v[0].name == "go" && v[0].args["what"] == "eat" && v[0].args["place"] == "home", "{who}: {:?}", v[0]);
            assert_eq!(s, said, "{who}");
        }
        // two of them at once, and with a comma in one
        let (_, v) = written("[say(person=\"Toma\", text=\"Well, there you are.\"), go(what=\"work\")]", &KIT);
        assert!(v.len() == 2 && v[0].args["text"] == "Well, there you are." && v[1].args["what"] == "work", "{v:?}");
        let (_, v) = written(">> remember {\"text\": \"He owes me\n twelve coins\", \"weight\": 7}\n>> go {\"what\": \"work\"}", &KIT);
        assert!(v.len() == 2 && v[0].args["weight"] == 7, "{v:?}");
    }

    /// Whoever only talks has only talked.
    #[test]
    fn talk_is_talk() {
        for t in ["I will go (if it stops raining) and see.", "He said: {nothing}.", "Go home, Toma. (And stay there.)", "The price went from 3 to 5, and then back >> to 3.", "sing(la, la, la)"] {
            let (s, v) = written(t, &KIT);
            assert!(v.is_empty() && s == t, "{t}: {v:?} {s}");
        }
        assert_eq!(written("Hm.<|im_end|>", &[]).0, "Hm.");
    }

    #[test]
    fn told_in_words() {
        let mut a = Turn::new(Who::Assistant, "Off, then.");
        a.calls.push(Call { id: "c0".into(), name: "go".into(), args: json!({ "what": "eat" }) });
        let mut b = Turn::new(Who::Tool, "You set out.");
        b.reply_to = "c0".into();
        let v = in_words(&[Turn::new(Who::System, "You are Ada."), Turn::new(Who::User, "What now?"), a, b], &KIT);
        assert_eq!(v.iter().map(|t| t.role).collect::<Vec<_>>(), [Who::System, Who::User, Who::Assistant, Who::User]);
        assert!(v[0].content.starts_with("You are Ada.") && v[0].content.contains("- say:") && v[0].content.contains(">> go {"));
        assert!(v[2].content.contains(">> go {\"what\":\"eat\"}") && v[3].content.contains("You set out.") && v.iter().all(|t| t.calls.is_empty() && t.reply_to.is_empty()));
    }
}
