use super::services::quote;
use serde_json::Value;
use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const TIMEOUT: Duration = Duration::from_secs(15);
pub const PYTHON: &str = "python3";
pub const LIBRE_EXAMPLE: &str = "# Example: a LibreTranslate server (local or hosted).\n# {text} {source} {target} are filled in by the app.\ncurl -X POST -H \"Content-Type: application/json\" \\\n  -d '{\"q\": \"{text}\", \"source\": \"{source}\", \"target\": \"{target}\", \"format\": \"text\"}' \\\n  http://localhost:5000/translate\n";

const TEXT_KEYS: [&str; 5] = ["q", "text", "query", "input", "content"];
const SRC_KEYS: [&str; 6] = ["source", "source_lang", "sourceLang", "from", "sl", "src"];
const TGT_KEYS: [&str; 6] = ["target", "target_lang", "targetLang", "to", "tl", "tgt"];
const ANSWER_PATHS: [&str; 13] = [
    "translatedText",
    "translation",
    "translated_text",
    "translated",
    "result",
    "text",
    "output",
    "translations.0.text",
    "translations.0.translatedText",
    "data.translations.0.translatedText",
    "data.translation",
    "0.translatedText",
    "0.text",
];
const PLACEHOLDERS: [&str; 3] = ["{text}", "{source}", "{target}"];
const TAKES_VALUE: [&str; 15] = [
    "-o",
    "--output",
    "-m",
    "--max-time",
    "--connect-timeout",
    "-A",
    "--user-agent",
    "-e",
    "--referer",
    "-u",
    "--user",
    "-b",
    "--cookie",
    "-w",
    "--write-out",
];
const DATA_FLAGS: [&str; 7] = ["-d", "--data", "--data-raw", "--data-binary", "--data-ascii", "--data-urlencode", "--json"];

const RUNNER: &str = r#"import importlib.util, json, os, sys
real = sys.stdout
sys.stdout = sys.stderr
def done(**answer):
    real.write(json.dumps(answer))
    real.flush()
    sys.exit(0)
path = sys.argv[1]
data = json.load(sys.stdin)
spec = importlib.util.spec_from_file_location("dc_custom_translator", path)
if spec is None or spec.loader is None:
    done(error="cannot load " + path)
try:
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
except Exception as e:
    done(error=type(e).__name__ + ": " + str(e))
fn = getattr(mod, "translate", None)
if not callable(fn):
    done(error=os.path.basename(path) + " has no translate(text, source, target) function")
try:
    out = fn(data["text"], data["source"], data["target"])
except Exception as e:
    done(error=type(e).__name__ + ": " + str(e))
done(result=str(out).strip() if out else None)
"#;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Curl {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub data: Vec<String>,
    pub get: bool,
}

impl Curl {
    fn header(&self, key: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    fn set_header(&mut self, key: &str, value: &str) {
        match self.headers.iter_mut().find(|(k, _)| k == key) {
            Some(entry) => entry.1 = value.to_string(),
            None => self.headers.push((key.to_string(), value.to_string())),
        }
    }

    fn default_header(&mut self, key: &str, value: &str) {
        if self.header(key).is_none() {
            self.headers.push((key.to_string(), value.to_string()));
        }
    }
}

pub fn clean(snippet: &str) -> (String, String) {
    let response = regex::Regex::new(r"(?i)^#\s*response\s*:\s*(\S+)").unwrap();
    let mut resp = String::new();
    let mut lines = Vec::new();
    let snippet = snippet.replace("\r\n", "\n");
    for line in snippet.split('\n') {
        let st = line.trim();
        if st.starts_with('#') {
            if let Some(c) = response.captures(st) {
                resp = c[1].to_string();
            }
            continue;
        }
        lines.push(line);
    }
    let cmd = lines.join("\n");
    let joined = regex::Regex::new(r"[\\^]\s*\n").unwrap().replace_all(&cmd, " ").to_string();
    (joined.split('\n').collect::<Vec<_>>().join(" ").trim().to_string(), resp)
}

fn fill(value: &str, text: &str, src: &str, tgt: &str, enc: &dyn Fn(&str) -> String) -> String {
    value.replace("{text}", &enc(text)).replace("{source}", &enc(src)).replace("{target}", &enc(tgt))
}

fn plain(v: &str) -> String {
    v.to_string()
}

fn quote_plus(v: &str) -> String {
    quote(v, " ").replace(' ', "+")
}

fn json_inner(v: &str) -> String {
    let s = serde_json::to_string(v).unwrap_or_default();
    s[1..s.len() - 1].to_string()
}

fn has_placeholder(s: &str) -> bool {
    PLACEHOLDERS.iter().any(|p| s.contains(p))
}

fn program_name(arg: &str) -> String {
    Path::new(arg).file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn is_curl(arg: &str) -> bool {
    matches!(program_name(arg).as_str(), "curl" | "curl.exe")
}

pub fn parse_curl(cmd: &str) -> Result<Curl, String> {
    let argv = shlex::split(cmd).ok_or("could not read the curl command (No closing quotation)")?;
    if argv.first().is_none_or(|a| !is_curl(a)) {
        return Err("not a curl command".into());
    }
    let mut out = Curl::default();
    let mut i = 1;
    while i < argv.len() {
        let a = argv[i].as_str();
        let next = argv.get(i + 1).cloned().unwrap_or_default();
        match a {
            "-X" | "--request" => {
                out.method = next.to_uppercase();
                i += 2;
            }
            "-H" | "--header" => {
                if let Some((k, v)) = next.split_once(':') {
                    out.set_header(k.trim(), v.trim());
                }
                i += 2;
            }
            _ if DATA_FLAGS.contains(&a) => {
                out.data.push(next);
                if a == "--json" {
                    out.default_header("Content-Type", "application/json");
                }
                i += 2;
            }
            "--url" => {
                out.url = next;
                i += 2;
            }
            "-G" | "--get" => {
                out.get = true;
                i += 1;
            }
            "-A" | "--user-agent" => {
                out.set_header("User-Agent", &next);
                i += 2;
            }
            _ if TAKES_VALUE.contains(&a) => i += 2,
            _ if a.starts_with('-') => i += 1,
            _ => {
                if out.url.is_empty() {
                    out.url = a.to_string();
                }
                i += 1;
            }
        }
    }
    if out.url.is_empty() {
        return Err("the curl command has no URL".into());
    }
    if !out.url.contains("://") {
        out.url = format!("http://{}", out.url);
    }
    if out.method.is_empty() {
        out.method = if !out.data.is_empty() && !out.get { "POST" } else { "GET" }.into();
    }
    Ok(out)
}

fn json_fill(value: &mut Value, text: &str, src: &str, tgt: &str) {
    match value {
        Value::Object(map) => {
            for (k, v) in map.iter_mut() {
                if TEXT_KEYS.contains(&k.as_str()) && (v.is_string() || v.is_array()) {
                    *v = if v.is_array() { Value::from(vec![text]) } else { Value::from(text) };
                } else if SRC_KEYS.contains(&k.as_str()) && v.is_string() {
                    *v = Value::from(src);
                } else if TGT_KEYS.contains(&k.as_str()) && v.is_string() {
                    *v = Value::from(tgt);
                } else {
                    json_fill(v, text, src, tgt);
                }
            }
        }
        Value::Array(list) => {
            for v in list {
                json_fill(v, text, src, tgt);
            }
        }
        _ => {}
    }
}

fn dig<'a>(data: &'a Value, path: &str) -> Option<&'a Value> {
    let mut cur = data;
    for part in path.split('.') {
        cur = match cur {
            Value::Array(list) => list.get(part.parse::<usize>().ok()?)?,
            Value::Object(map) => map.get(part)?,
            _ => return None,
        };
    }
    Some(cur)
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

fn nonempty(s: &str) -> Option<String> {
    let t = s.trim();
    (!t.is_empty()).then(|| t.to_string())
}

pub fn extract_answer(body: &str, path: &str) -> Result<Option<String>, String> {
    let Ok(data) = serde_json::from_str::<Value>(body) else {
        return Ok(nonempty(body));
    };
    if let Value::String(s) = &data {
        return Ok(nonempty(s));
    }
    let given = path.replace('[', ".").replace(']', "");
    let paths: Vec<&str> = if path.is_empty() { ANSWER_PATHS.to_vec() } else { vec![given.as_str()] };
    for p in paths {
        let found = match dig(&data, p) {
            Some(Value::Array(list)) if list.first().is_some_and(Value::is_string) => {
                Some(list.iter().map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())).collect::<Vec<_>>().join(" "))
            }
            Some(Value::String(s)) => Some(s.clone()),
            _ => None,
        };
        if let Some(answer) = found.as_deref().and_then(nonempty) {
            return Ok(Some(answer));
        }
    }
    if let Some(err) = data.get("error").filter(|e| truthy(e)) {
        return Err(err.as_str().map(str::to_string).unwrap_or_else(|| err.to_string()));
    }
    Err("answer has no recognisable translation field - add a line  # response: <field>  to the snippet".into())
}

#[derive(Debug)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

pub fn build_request(cmd: &str, text: &str, src: &str, tgt: &str) -> Result<(Request, String), String> {
    let mut spec = parse_curl(cmd)?;
    let url_has_ph = has_placeholder(&spec.url);
    let mut url = fill(&spec.url, text, src, tgt, &|v| quote(v, "/"));
    let shown = spec.url.clone();
    spec.headers = spec.headers.iter().map(|(k, v)| (k.clone(), fill(v, text, src, tgt, &plain))).collect();
    spec.default_header("User-Agent", "OSC-DreamChatbox");
    let mut body = None;
    if !spec.data.is_empty() {
        let mut raw = spec.data.join("&");
        let ctype = spec.header("Content-Type").unwrap_or("").to_lowercase();
        let trimmed = raw.trim_start();
        let is_json = ctype.contains("json") || trimmed.starts_with('{') || trimmed.starts_with('[');
        if is_json {
            if has_placeholder(&raw) {
                raw = fill(&raw, text, src, tgt, &json_inner);
            } else if let Ok(mut value) = serde_json::from_str::<Value>(&raw) {
                json_fill(&mut value, text, src, tgt);
                raw = value.to_string();
            }
            spec.default_header("Content-Type", "application/json");
        } else {
            raw = fill(&raw, text, src, tgt, &quote_plus);
            spec.default_header("Content-Type", "application/x-www-form-urlencoded");
        }
        if spec.get {
            url.push(if url.contains('?') { '&' } else { '?' });
            url.push_str(&raw);
        } else {
            body = Some(raw);
        }
    } else if !url_has_ph && spec.method == "GET" {
        return Err("the command sends neither {text} nor a body".into());
    }
    Ok((Request { method: spec.method, url, headers: spec.headers, body }, shown))
}

fn run_curl(cmd: &str, resp: &str, text: &str, src: &str, tgt: &str) -> Result<Option<String>, String> {
    let (req, shown) = build_request(cmd, text, src, tgt)?;
    let agent = ureq::AgentBuilder::new().timeout(TIMEOUT).build();
    let mut call = agent.request(&req.method, &req.url);
    for (k, v) in &req.headers {
        call = call.set(k, v);
    }
    let result = match &req.body {
        Some(body) => call.send_string(body),
        None => call.call(),
    };
    match result {
        Ok(r) => extract_answer(&r.into_string().unwrap_or_default(), resp),
        Err(ureq::Error::Status(code, r)) => {
            let detail: String = r.into_string().unwrap_or_default().chars().take(200).collect();
            Err(format!("HTTP {code} {detail}").trim().to_string())
        }
        Err(e) => Err(format!("{shown} not reachable ({e})")),
    }
}

struct Output {
    code: i32,
    out: String,
    err: String,
}

fn run_process(argv: &[String], stdin: Option<String>, cwd: Option<&Path>) -> Result<Option<Output>, std::io::Error> {
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..])
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let mut child = cmd.spawn()?;
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        std::thread::spawn(move || {
            let _ = pipe.write_all(text.as_bytes());
        });
    }
    let read = |mut pipe: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = pipe.read_to_end(&mut b);
            String::from_utf8_lossy(&b).to_string()
        })
    };
    let out_t = read(Box::new(child.stdout.take().unwrap()));
    let err_t = read(Box::new(child.stderr.take().unwrap()));
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            unsafe {
                libc::killpg(child.id() as i32, libc::SIGKILL);
            }
            let out = out_t.join().unwrap_or_default();
            let err = err_t.join().unwrap_or_default();
            return Ok(Some(Output { code: status.code().unwrap_or(-1), out, err }));
        }
        if start.elapsed() > TIMEOUT {
            unsafe {
                libc::killpg(child.id() as i32, libc::SIGKILL);
            }
            let _ = child.wait();
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn run_command(cmd: &str, text: &str, src: &str, tgt: &str) -> Result<Option<String>, String> {
    let argv = shlex::split(cmd).ok_or("could not read the command (No closing quotation)")?;
    if argv.is_empty() {
        return Err("the snippet is empty".into());
    }
    let uses_text = argv.iter().any(|a| a.contains("{text}"));
    let argv: Vec<String> = argv.iter().map(|a| fill(a, text, src, tgt, &plain)).collect();
    let stdin = (!uses_text).then(|| text.to_string());
    let run = match run_process(&argv, stdin, None) {
        Ok(run) => run,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(format!("command not found: {}", argv[0])),
        Err(e) => return Err(format!("{}: {e}", argv[0])),
    };
    let Some(run) = run else {
        return Err(format!("{} took longer than {} s", argv[0], TIMEOUT.as_secs()));
    };
    if run.code != 0 {
        let last = run.err.trim().lines().last().map(|l| format!(": {l}")).unwrap_or_default();
        return Err(format!("{} exited with {}{last}", argv[0], run.code));
    }
    Ok(nonempty(&run.out))
}

pub fn python_missing_hint() -> String {
    format!("{PYTHON} is not installed – a .py translator needs Python 3 (Arch: sudo pacman -S python)")
}

pub fn read_python_answer(out: &str, err: &str, code: i32) -> Result<Option<String>, String> {
    match serde_json::from_str::<Value>(out.trim()) {
        Ok(answer) => {
            if let Some(e) = answer.get("error").and_then(Value::as_str) {
                return Err(e.to_string());
            }
            Ok(answer.get("result").and_then(Value::as_str).and_then(nonempty))
        }
        Err(_) => {
            let last = err.trim().lines().last().map(|l| format!(": {l}")).unwrap_or_default();
            Err(format!("{PYTHON} exited with {code}{last}"))
        }
    }
}

fn run_python(path: &Path, text: &str, src: &str, tgt: &str) -> Result<Option<String>, String> {
    let argv = vec![PYTHON.to_string(), "-c".into(), RUNNER.into(), path.to_string_lossy().to_string()];
    let input = serde_json::json!({"text": text, "source": src, "target": tgt}).to_string();
    let run = match run_process(&argv, Some(input), path.parent().filter(|d| d.is_dir())) {
        Ok(run) => run,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(python_missing_hint()),
        Err(e) => return Err(format!("{PYTHON}: {e}")),
    };
    let Some(run) = run else {
        return Err(format!("{} took longer than {} s", path.display(), TIMEOUT.as_secs()));
    };
    read_python_answer(&run.out, &run.err, run.code)
}

fn expand(path: &str) -> std::path::PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => dirs::home_dir().unwrap_or_default().join(rest),
        None => std::path::PathBuf::from(path),
    }
}

pub fn python_file(cmd: &str) -> Option<std::path::PathBuf> {
    let argv = shlex::split(cmd)?;
    let [one] = argv.as_slice() else { return None };
    one.to_lowercase().ends_with(".py").then(|| expand(one))
}

pub fn translate(snippet: &str, file_path: &str, text: &str, src: &str, tgt: &str) -> Result<Option<String>, String> {
    let file_path = file_path.trim();
    let mut snippet = snippet.to_string();
    if !file_path.is_empty() {
        let p = expand(file_path);
        if !p.is_file() {
            return Err(format!("file not found: {}", p.display()));
        }
        if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("py")) {
            return run_python(&p, text, src, tgt);
        }
        snippet = String::from_utf8_lossy(&std::fs::read(&p).map_err(|e| e.to_string())?).to_string();
    }
    let (cmd, resp) = clean(&snippet);
    if cmd.is_empty() {
        return Err("no command set - paste one or choose a file".into());
    }
    if let Some(p) = python_file(&cmd).filter(|p| p.is_file()) {
        return run_python(&p, text, src, tgt);
    }
    let first = cmd.split_whitespace().next().unwrap_or("").trim_matches(|c| c == '\'' || c == '"');
    if is_curl(first) {
        return run_curl(&cmd, &resp, text, src, tgt);
    }
    run_command(&cmd, text, src, tgt)
}

pub fn is_configured(snippet: &str) -> bool {
    let s = snippet.trim();
    !s.is_empty() && s != LIBRE_EXAMPLE.trim()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_joins_lines_and_reads_response() {
        let (cmd, resp) = clean("# response: data.out[0]\ncurl -X POST \\\n  http://x/tr\r\n");
        assert_eq!(cmd, "curl -X POST    http://x/tr");
        assert_eq!(resp, "data.out[0]");
    }

    #[test]
    fn libre_example_is_parsed_like_python() {
        let (cmd, _) = clean(LIBRE_EXAMPLE);
        let spec = parse_curl(&cmd).unwrap();
        assert_eq!(spec.method, "POST");
        assert_eq!(spec.url, "http://localhost:5000/translate");
        assert_eq!(spec.header("Content-Type"), Some("application/json"));
        let (req, _) = build_request(&cmd, "Ein \"Satz\"", "de", "en").unwrap();
        let body: Value = serde_json::from_str(req.body.as_deref().unwrap()).unwrap();
        assert_eq!(body["q"], "Ein \"Satz\"");
        assert_eq!(body["target"], "en");
        assert_eq!(req.headers.iter().find(|(k, _)| k == "User-Agent").unwrap().1, "OSC-DreamChatbox");
    }

    #[test]
    fn doc_example_without_placeholders_gets_filled() {
        let cmd = r#"curl -d '{"q": "Hello", "source": "auto", "target": "es", "alternatives": ["x"]}' localhost:5000/translate"#;
        let (req, shown) = build_request(cmd, "Hallo", "de", "fr").unwrap();
        assert_eq!(shown, "http://localhost:5000/translate");
        let body: Value = serde_json::from_str(req.body.as_deref().unwrap()).unwrap();
        assert_eq!((body["q"].as_str(), body["source"].as_str(), body["target"].as_str()), (Some("Hallo"), Some("de"), Some("fr")));
    }

    #[test]
    fn form_and_get_requests() {
        let (req, _) = build_request("curl -G -d 'q={text}&tl={target}' https://x/api", "a b&c", "de", "en").unwrap();
        assert_eq!(req.url, "https://x/api?q=a+b%26c&tl=en");
        assert!(req.body.is_none() && req.method == "GET");
        let (req, _) = build_request("curl https://x/t/{target}/{text}", "a/b c", "de", "en").unwrap();
        assert_eq!(req.url, "https://x/t/en/a/b%20c");
        assert!(build_request("curl https://x/api", "a", "de", "en").unwrap_err().contains("neither"));
        assert_eq!(parse_curl("wget x").unwrap_err(), "not a curl command");
        assert_eq!(parse_curl("curl -s").unwrap_err(), "the curl command has no URL");
    }

    #[test]
    fn answers_are_found() {
        assert_eq!(extract_answer(r#"{"translatedText": " Hi "}"#, "").unwrap().as_deref(), Some("Hi"));
        assert_eq!(extract_answer(r#"{"translations": [{"text": "Yo"}]}"#, "").unwrap().as_deref(), Some("Yo"));
        assert_eq!(extract_answer(r#"{"a": {"b": ["x", "y"]}}"#, "a.b").unwrap().as_deref(), Some("x y"));
        assert_eq!(extract_answer(r#"{"out": [{"t": "z"}]}"#, "out[0].t").unwrap().as_deref(), Some("z"));
        assert_eq!(extract_answer("plain text\n", "").unwrap().as_deref(), Some("plain text"));
        assert_eq!(extract_answer(r#""quoted""#, "").unwrap().as_deref(), Some("quoted"));
        assert_eq!(extract_answer(r#"{"error": "bad key"}"#, "").unwrap_err(), "bad key");
        assert!(extract_answer(r#"{"x": 1}"#, "").unwrap_err().contains("# response:"));
    }

    #[test]
    fn commands_run_without_shell() {
        assert_eq!(translate("printf %s-%s {target} {text}", "", "Hallo", "de", "en").unwrap().as_deref(), Some("en-Hallo"));
        assert_eq!(translate("cat", "", "via stdin", "de", "en").unwrap().as_deref(), Some("via stdin"));
        assert_eq!(translate("viewshot-no-such-tool {text}", "", "x", "de", "en").unwrap_err(), "command not found: viewshot-no-such-tool");
        assert!(translate("sh -c 'echo boom >&2; exit 3'", "", "x", "de", "en").unwrap_err().starts_with("sh exited with 3: boom"));
        assert_eq!(translate("# only a comment", "", "x", "de", "en").unwrap_err(), "no command set - paste one or choose a file");
    }

    #[test]
    fn python_answers_are_read() {
        assert_eq!(read_python_answer(r#"{"result": " Hi "}"#, "", 0).unwrap().as_deref(), Some("Hi"));
        assert_eq!(read_python_answer(r#"{"result": null}"#, "", 0).unwrap(), None);
        assert_eq!(read_python_answer(r#"{"error": "ValueError: x"}"#, "", 0).unwrap_err(), "ValueError: x");
        assert_eq!(read_python_answer("", "Traceback\nSyntaxError: bad", 1).unwrap_err(), "python3 exited with 1: SyntaxError: bad");
        assert!(python_missing_hint().contains("python3"));
        assert_eq!(python_file("~/tr.py").unwrap(), dirs::home_dir().unwrap().join("tr.py"));
        assert!(python_file("python3 tr.py").is_none());
    }

    #[test]
    fn python_file_runs_in_subprocess() {
        if crate::convert::which(PYTHON).is_none() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("viewshot_custom_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("my_tr.py");
        std::fs::write(&file, "print('noise')\ndef translate(text, source, target):\n    return f'{target}:{text[::-1]}'\n").unwrap();
        assert_eq!(translate("", file.to_str().unwrap(), "abc", "de", "en").unwrap().as_deref(), Some("en:cba"));
        assert_eq!(translate(file.to_str().unwrap(), "", "xy", "de", "fr").unwrap().as_deref(), Some("fr:yx"));
        std::fs::write(&file, "x = 1\n").unwrap();
        assert_eq!(translate("", file.to_str().unwrap(), "a", "de", "en").unwrap_err(), "my_tr.py has no translate(text, source, target) function");
        std::fs::write(&file, "def translate(t, s, d):\n    raise ValueError('nope')\n").unwrap();
        assert_eq!(translate("", file.to_str().unwrap(), "a", "de", "en").unwrap_err(), "ValueError: nope");
        assert!(translate("", "/no/such/file.py", "a", "de", "en").unwrap_err().starts_with("file not found"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn configured_only_with_own_snippet() {
        assert!(!is_configured(""));
        assert!(!is_configured(LIBRE_EXAMPLE));
        assert!(is_configured("argos-translate --from {source} --to {target} {text}"));
    }
}
