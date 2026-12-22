//! Translation backends: free Google Translate (gtx) and OpenAI-compatible APIs.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;

/// Map a human language name (as used by Comic Translate's UI) to a code.
pub fn lang_code(name: &str) -> String {
    let table: &[(&str, &str)] = &[
        ("auto", "auto"),
        ("japanese", "ja"),
        ("korean", "ko"),
        ("chinese", "zh-CN"),
        ("simplified chinese", "zh-CN"),
        ("traditional chinese", "zh-TW"),
        ("english", "en"),
        ("french", "fr"),
        ("russian", "ru"),
        ("german", "de"),
        ("dutch", "nl"),
        ("spanish", "es"),
        ("italian", "it"),
        ("portuguese", "pt"),
        ("brazilian portuguese", "pt"),
        ("turkish", "tr"),
        ("polish", "pl"),
        ("thai", "th"),
        ("vietnamese", "vi"),
        ("hungarian", "hu"),
        ("indonesian", "id"),
        ("finnish", "fi"),
        ("arabic", "ar"),
        ("hebrew", "he"),
        ("czech", "cs"),
        ("croatian", "hr"),
        ("persian", "fa"),
        ("romanian", "ro"),
        ("mongolian", "mn"),
        ("ukrainian", "uk"),
        ("greek", "el"),
        ("danish", "da"),
        ("swedish", "sv"),
        ("norwegian", "no"),
    ];
    let n = name.trim().to_ascii_lowercase();
    for (k, v) in table {
        if *k == n {
            return (*v).to_string();
        }
    }
    // Substring matching only for reasonably long names, so short codes like
    // "or" cannot accidentally match "korean".
    if n.len() >= 4 {
        for (k, v) in table {
            if k.contains(&n) || n.contains(*k) {
                return (*v).to_string();
            }
        }
    }
    let bytes = n.as_bytes();
    if bytes.len() == 2 && bytes.iter().all(|b| b.is_ascii_alphabetic()) {
        return n;
    }
    "en".to_string()
}

pub struct GoogleTranslator {
    pub sl: String,
    pub tl: String,
}

impl GoogleTranslator {
    pub fn new(sl: &str, tl: &str) -> Self {
        Self {
            sl: lang_code(sl),
            tl: lang_code(tl),
        }
    }

    /// Batch-translate several strings, chunking the request to stay within
    /// URL limits. Falls back to per-item requests on failure.
    pub fn translate_batch(&self, texts: &[String]) -> Vec<String> {
        let mut out = vec![String::new(); texts.len()];
        let mut start = 0;
        while start < texts.len() {
            let mut end = start;
            let mut len = 0usize;
            while end < texts.len() && (len + texts[end].len() < 2500 || end == start) {
                len += texts[end].len() + 7;
                end += 1;
            }
            let chunk = &texts[start..end];
            match self.batch_once(chunk) {
                Ok(v) if v.len() == chunk.len() => {
                    for (i, s) in v.into_iter().enumerate() {
                        out[start + i] = s;
                    }
                }
                _ => {
                    for (i, t) in chunk.iter().enumerate() {
                        if let Ok(s) = self.translate(t) {
                            out[start + i] = s;
                        }
                    }
                }
            }
            start = end;
            std::thread::sleep(Duration::from_millis(150));
        }
        out
    }

    fn batch_once(&self, texts: &[String]) -> Result<Vec<String>, String> {
        let mut url = format!(
            "https://clients5.google.com/translate_a/t?client=dict-chrome-ex&sl={}&tl={}",
            urlencode(&self.sl),
            urlencode(&self.tl)
        );
        for t in texts {
            url.push_str("&q=");
            url.push_str(&urlencode(t));
        }
        let mut last = String::new();
        for attempt in 0..3 {
            match ureq::get(&url)
                .set("User-Agent", "Mozilla/5.0")
                .timeout(Duration::from_secs(30))
                .call()
            {
                Ok(resp) => match resp.into_string() {
                    Ok(body) => {
                        if let Ok(v) = serde_json::from_str::<Value>(&body) {
                            let arr = v.as_array().cloned().unwrap_or_default();
                            let mut res = Vec::new();
                            for item in arr {
                                if let Some(s) = item.as_str() {
                                    res.push(s.to_string());
                                } else if let Some(inner) = item.as_array() {
                                    let mut joined = String::new();
                                    for seg in inner {
                                        if let Some(s) = seg.get(0).and_then(|x| x.as_str()) {
                                            joined.push_str(s);
                                        }
                                    }
                                    res.push(joined);
                                }
                            }
                            if !res.is_empty() {
                                return Ok(res);
                            }
                        }
                        last = "unexpected response".into();
                    }
                    Err(e) => last = e.to_string(),
                },
                Err(e) => last = e.to_string(),
            }
            std::thread::sleep(Duration::from_millis(700 * (attempt as u64 + 1)));
        }
        Err(last)
    }

    pub fn translate(&self, text: &str) -> Result<String, String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }
        let url = format!(
            "https://translate.googleapis.com/translate_a/single?client=gtx&dt=t&sl={}&tl={}&q={}",
            urlencode(&self.sl),
            urlencode(&self.tl),
            urlencode(text)
        );
        let mut last = String::new();
        for attempt in 0..3 {
            match ureq::get(&url)
                .set("User-Agent", "Mozilla/5.0")
                .timeout(Duration::from_secs(20))
                .call()
            {
                Ok(resp) => match resp.into_string() {
                    Ok(body) => {
                        if let Ok(v) = serde_json::from_str::<Value>(&body) {
                            if let Some(arr) = v.get(0).and_then(|a| a.as_array()) {
                                let mut out = String::new();
                                for seg in arr {
                                    if let Some(s) = seg.get(0).and_then(|s| s.as_str()) {
                                        out.push_str(s);
                                    }
                                }
                                return Ok(out);
                            }
                        }
                        last = "unexpected response".into();
                    }
                    Err(e) => last = e.to_string(),
                },
                Err(e) => last = e.to_string(),
            }
            std::thread::sleep(Duration::from_millis(400 * (attempt as u64 + 1)));
        }
        Err(last)
    }
}

/// Translate a page's blocks through an OpenAI-compatible `/v1/chat/completions`.
pub fn translate_openai(
    endpoint: &str,
    api_key: &str,
    model: &str,
    items: &[(String, String)],
    sl: &str,
    tl: &str,
) -> Result<HashMap<String, String>, String> {
    let map: serde_json::Map<String, Value> = items
        .iter()
        .map(|(k, v)| (k.clone(), Value::String(v.clone())))
        .collect();
    let user = format!(
        "Make the translation sound as natural as possible.\nTranslate this:\n{}",
        serde_json::to_string_pretty(&Value::Object(map)).unwrap()
    );
    let system = format!(
        "You are an expert translator who translates {} to {}. You pay attention to style, formality, idioms, slang etc. DO NOT give explanations.",
        sl, tl
    );
    let body = json!({
        "model": model,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user},
        ],
        "temperature": 0.3,
    });
    let url = format!("{}/v1/chat/completions", endpoint.trim_end_matches('/'));
    let mut req = ureq::post(&url).set("Content-Type", "application/json");
    if !api_key.is_empty() {
        req = req.set("Authorization", &format!("Bearer {api_key}"));
    }
    let resp = req
        .timeout(Duration::from_secs(180))
        .send_string(&body.to_string())
        .map_err(|e| e.to_string())?;
    let text = resp.into_string().map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let content = v["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| "no content in response".to_string())?;
    let start = content.find('{').ok_or("no JSON in response")?;
    let end = content.rfind('}').ok_or("no JSON in response")?;
    let parsed: HashMap<String, Value> =
        serde_json::from_str(&content[start..=end]).map_err(|e| e.to_string())?;
    let mut out = HashMap::new();
    for (k, val) in parsed {
        out.insert(k, val.as_str().map(|s| s.to_string()).unwrap_or_default());
    }
    Ok(out)
}

pub fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
