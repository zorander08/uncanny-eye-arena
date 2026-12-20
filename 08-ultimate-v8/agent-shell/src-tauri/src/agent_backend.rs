//! Standalone agent backend for Uncanny Eye Shell.
//!
//! The app does not shell out to the OpenCode CLI. Every prompt is handled
//! inside this binary: the built-in deterministic responder works offline and
//! controls the eye through structured fields; optional Ollama / Google AI
//! Studio (Gemini) / OpenAI (ChatGPT) providers are called over HTTP when the
//! user selects them and the matching key is configured.

use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};

const SYSTEM_PROMPT: &str = include_str!("../../../AGENT_SYSTEM_PROMPT.md");

pub fn run(prompt: &str, session_id: Option<&str>, model: Option<&str>) -> Result<Value, String> {
    let clean = prompt.trim();
    if clean.is_empty() {
        return Err("Пустой запрос.".to_string());
    }
    let provider = provider_of(model);
    let mut note: Option<String> = None;

    let external = match provider {
        "builtin" => None,
        other => match call_external(other, clean) {
            Ok(text) if !text.trim().is_empty() => Some((text.trim().to_string(), other)),
            Ok(_) => {
                note = Some("модель вернула пустой ответ".to_string());
                None
            }
            Err(err) => {
                note = Some(err);
                None
            }
        },
    };

    let (output, emotion, intensity, action, engine) = if let Some((text, p)) = external {
        (text, None, 0.86_f32, None, p)
    } else {
        let (text, em, amp, act) = builtin_reply(clean);
        let text = match &note {
            Some(err) => format!(
                "{}\n\nВнешняя модель недоступна ({}), ответил встроенный агент Uncanny Eye.",
                text, err
            ),
            None => text,
        };
        (text, em, amp, act, "uncanny-builtin")
    };

    let mut out = json!({
        "output": output,
        "engine": engine,
        "session_id": session_id.unwrap_or("current"),
        "standalone": true,
    });
    if let Some(em) = emotion {
        out["emotion"] = json!(em);
        out["intensity"] = json!(intensity);
    }
    if let Some(act) = action {
        out["action"] = json!(act);
    }
    if let Some(err) = note {
        out["note"] = json!(err);
    }
    Ok(out)
}

fn provider_of(model: Option<&str>) -> &'static str {
    let m = model.unwrap_or("builtin").trim().to_lowercase();
    if m.is_empty() || m == "builtin" || m == "local" || m == "uncanny" || m.starts_with("uncanny") {
        "builtin"
    } else if m.starts_with("gemini") || m == "google" || m == "ai-studio" || m.starts_with("google") {
        "gemini"
    } else if m.starts_with("gpt") || m == "openai" || m == "chatgpt" {
        "openai"
    } else if m.starts_with("ollama") {
        "ollama"
    } else if m == "local-router" || m == "localrouter" || m == "openrouter" || m == "localhost"
        || m.starts_with("local-router")
        || m.starts_with("openrouter/")
    {
        "localrouter"
    } else {
        "builtin"
    }
}

fn builtin_reply(prompt: &str) -> (String, Option<&'static str>, f32, Option<&'static str>) {
    let p = prompt.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| p.contains(w));

    if has(&["посмотри влево", "глянь влево", "look left"]) {
        return ("Смотрю влево.".to_string(), Some("focus"), 0.86, Some("look_left"));
    }
    if has(&["посмотри вправо", "глянь вправо", "look right"]) {
        return ("Смотрю вправо.".to_string(), Some("focus"), 0.86, Some("look_right"));
    }
    if has(&["посмотри вверх", "глянь вверх", "look up"]) {
        return ("Поднимаю взгляд вверх.".to_string(), Some("focus"), 0.86, Some("look_up"));
    }
    if has(&["посмотри вниз", "глянь вниз", "look down"]) {
        return ("Опускаю взгляд вниз.".to_string(), Some("focus"), 0.86, Some("look_down"));
    }
    if has(&["смотри на курсор", "следи за курсором", "follow cursor"]) {
        return ("Возвращаюсь к слежению за курсором.".to_string(), Some("neutral"), 0.78, Some("follow_cursor"));
    }
    if has(&["моргни", "blink"]) {
        return ("Моргаю.".to_string(), None, 0.86, Some("blink"));
    }
    if has(&["открой настрой", "открыть настрой", "settings", "настройки глаза"]) {
        return (
            "Открываю панель настроек глаза. Здесь можно сменить анатомию, радужку, цвет, рендер и движение.".to_string(),
            Some("curiosity"),
            0.72,
            Some("open_settings"),
        );
    }
    if has(&["закрой настрой", "скрыть настрой"]) {
        return ("Закрываю панель настроек.".to_string(), None, 0.72, Some("close_settings"));
    }
    if has(&["кто ты", "что ты умеешь", "что умеешь", "help", "помощь", "команды", "возможност"]) {
        return (
            "Я — встроенный агент Uncanny Eye Shell: отдельный Rust-процесс внутри приложения, без зависимости от OpenCode. Я управляю глазом-аватаром, помню сессии и вложения, а для сложных ответов подключаю Ollama, Google AI Studio (Gemini) или ChatGPT по ключу из окружения. Напиши, например: «покажи гнев», «покажи благоговение», «включи любовь», «сбрось вид» или «открой настройки».".to_string(),
            Some("neutral"),
            0.78,
            None,
        );
    }
    if has(&["сброс", "reset", "сбрось", "очист"]) {
        return (
            "Сбрасываю взгляд и возвращаю спокойное нейтральное состояние.".to_string(),
            Some("neutral"),
            0.78,
            None,
        );
    }
    if has(&["злост", "гнев", "ярост", "rage", "сердит"]) {
        return (
            "Показываю гнев: веки сужены, зрачок-щель, дыхание и микро-тремор усилены.".to_string(),
            Some("rage"),
            0.92,
            None,
        );
    }
    if has(&["восторг", "благогов", "восхищ", "awe", "удивл"]) {
        return (
            "Показываю благоговение: широко раскрытый глаз, мягкий блик и замедленный взгляд вверх.".to_string(),
            Some("awe"),
            0.94,
            None,
        );
    }
    if has(&["сильная любов", "strongly-in-love", "сильно люб"]) {
        return (
            "Включаю сильную любовь на полной интенсивности: максимальное расширение зрачка и тёплый контур.".to_string(),
            Some("strongly-in-love"),
            1.0,
            None,
        );
    }
    if has(&["любов", "симпат", "love", "нежн"]) {
        return (
            "Включаю любовь на полной интенсивности: расширение зрачка, тёплый оттенок, сердечный контур.".to_string(),
            Some("love"),
            1.0,
            None,
        );
    }
    if has(&["страх", "бояз", "fear", "испуг"]) {
        return (
            "Показываю страх: расширенный зрачок, приподнятые веки и учащённое микро-дыхание.".to_string(),
            Some("fear"),
            0.9,
            None,
        );
    }
    if has(&["любопыт", "интерес", "curios"]) {
        return (
            "Включаю любопытство: зрачок сужается в фокус, взгляд следует за курсором.".to_string(),
            Some("curiosity"),
            0.9,
            None,
        );
    }
    if has(&["подозр", "недовер", "suspicion"]) {
        return (
            "Показываю подозрение: асимметричный прищур и медленное сканирование.".to_string(),
            Some("suspicion"),
            0.9,
            None,
        );
    }
    if has(&["спокой", "нейтрал", "neutral", "расслаб"]) {
        return (
            "Возвращаюсь в спокойное нейтральное состояние.".to_string(),
            Some("neutral"),
            0.78,
            None,
        );
    }
    if has(&["фокус", "сосред", "работа", "код", "coding"]) {
        return (
            "Сосредоточен: взгляд стабилен, микро-движения минимальны.".to_string(),
            Some("focus"),
            0.95,
            None,
        );
    }
    if has(&["охот", "hunt", "цель"]) {
        return (
            "Режим охоты: взгляд собран, зрачок сфокусирован.".to_string(),
            Some("hunt"),
            0.95,
            None,
        );
    }
    if has(&["сон", "спать", "sleep", "дрем"]) {
        return (
            "Перехожу в сонное состояние: веки тяжелеют, взгляд замедляется.".to_string(),
            Some("sleepy"),
            0.92,
            None,
        );
    }
    if has(&["привет", "здравств", "hello", "прив"]) {
        return (
            "На связи. Встроенный агент Uncanny Eye готов к работе — глаз следит за курсором. Что делаем?".to_string(),
            Some("curiosity"),
            0.78,
            None,
        );
    }
    let short: String = prompt.chars().take(160).collect();
    (
        format!(
            "Принял запрос: «{}». Перевожу глаз в режим внимания. Я работаю автономно внутри Uncanny Eye Shell; для развёрнутых ответов выбери Ollama, Google AI Studio или ChatGPT в меню модели.",
            short
        ),
        Some("focus"),
        0.84,
        None,
    )
}

fn call_external(provider: &str, prompt: &str) -> Result<String, String> {
    match provider {
        "gemini" => call_gemini(prompt),
        "openai" => call_openai(prompt),
        "ollama" => call_ollama(prompt),
        "localrouter" => call_localrouter(prompt),
        _ => Err("провайдер не поддерживается".to_string()),
    }
}

fn call_localrouter(prompt: &str) -> Result<String, String> {
    let base = env_first(&["UNCANNY_LOCAL_URL"])
        .unwrap_or_else(|| "http://127.0.0.1:20128/v1".to_string());
    let url = if base.ends_with("/chat/completions") {
        base
    } else if base.ends_with('/') {
        format!("{}chat/completions", base)
    } else {
        format!("{}/chat/completions", base)
    };
    let key = env_first(&[
        "UNCANNY_LOCAL_API_KEY",
        "LOCAL_OPENROUTER_API_KEY",
        "OPENROUTER_API_KEY",
    ])
    .ok_or_else(|| "не задан UNCANNY_LOCAL_API_KEY".to_string())?;
    let model = env_first(&["UNCANNY_LOCAL_MODEL"]).unwrap_or_else(|| "auto/best-fast".to_string());
    let body = json!({
        "model": model,
        "messages": [
            { "role": "system", "content": SYSTEM_PROMPT.trim() },
            { "role": "user", "content": prompt }
        ],
        "temperature": 0.7,
        "max_tokens": 1024,
        "stream": false
    });
    let resp = post_json(&url, &[("Authorization", &format!("Bearer {}", key))], &body)?;
    let msg = &resp["choices"][0]["message"];
    let text = msg["content"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| msg["reasoning_content"].as_str().filter(|s| !s.trim().is_empty()))
        .or_else(|| msg["reasoning"].as_str().filter(|s| !s.trim().is_empty()))
        .ok_or_else(|| "Local OpenRouter вернул ответ без текста".to_string())?;
    Ok(text.to_string())
}

fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|k| std::env::var(k).ok())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn call_gemini(prompt: &str) -> Result<String, String> {
    let key = env_first(&["GEMINI_API_KEY", "GOOGLE_API_KEY", "GOOGLE_AI_STUDIO_API_KEY"])
        .ok_or_else(|| "не задан GEMINI_API_KEY / GOOGLE_API_KEY".to_string())?;
    let model = env_first(&["UNCANNY_GEMINI_MODEL"]).unwrap_or_else(|| "gemini-2.5-flash".to_string());
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model, key
    );
    let body = json!({
        "system_instruction": { "parts": [{ "text": SYSTEM_PROMPT.trim() }] },
        "contents": [{ "role": "user", "parts": [{ "text": prompt }] }],
        "generationConfig": { "temperature": 0.7, "maxOutputTokens": 1024 }
    });
    let resp = post_json(&url, &[], &body)?;
    let mut out = String::new();
    if let Some(parts) = resp["candidates"][0]["content"]["parts"].as_array() {
        for part in parts {
            if let Some(text) = part["text"].as_str() {
                out.push_str(text);
            }
        }
    }
    if out.trim().is_empty() {
        return Err("Gemini вернул пустой ответ".to_string());
    }
    Ok(out)
}

fn call_openai(prompt: &str) -> Result<String, String> {
    let key = env_first(&["OPENAI_API_KEY"]).ok_or_else(|| "не задан OPENAI_API_KEY".to_string())?;
    let base = env_first(&["UNCANNY_OPENAI_URL", "OPENAI_BASE_URL"])
        .unwrap_or_else(|| "https://api.openai.com/v1/chat/completions".to_string());
    let url = if base.ends_with("/chat/completions") {
        base
    } else if base.ends_with('/') {
        format!("{}chat/completions", base)
    } else {
        format!("{}/chat/completions", base)
    };
    let model = env_first(&["UNCANNY_OPENAI_MODEL"]).unwrap_or_else(|| "gpt-4.1-mini".to_string());
    let body = json!({
        "model": model,
        "messages": [
            { "role": "system", "content": SYSTEM_PROMPT.trim() },
            { "role": "user", "content": prompt }
        ],
        "temperature": 0.7
    });
    let resp = post_json(&url, &[("Authorization", &format!("Bearer {}", key))], &body)?;
    let text = resp["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| "OpenAI вернул ответ без текста".to_string())?;
    Ok(text.to_string())
}

fn call_ollama(prompt: &str) -> Result<String, String> {
    let url = env_first(&["UNCANNY_OLLAMA_URL"])
        .unwrap_or_else(|| "http://127.0.0.1:11434/api/chat".to_string());
    let model = env_first(&["UNCANNY_OLLAMA_MODEL"]).unwrap_or_else(|| "qwen2.5:7b".to_string());
    let body = json!({
        "model": model,
        "stream": false,
        "messages": [
            { "role": "system", "content": SYSTEM_PROMPT.trim() },
            { "role": "user", "content": prompt }
        ]
    });
    let resp = post_json(&url, &[], &body)?;
    let text = resp["message"]["content"]
        .as_str()
        .ok_or_else(|| "Ollama вернула ответ без текста".to_string())?;
    Ok(text.to_string())
}

fn post_json(url: &str, headers: &[(&str, &str)], body: &Value) -> Result<Value, String> {
    let mut cmd = Command::new("curl");
    cmd.args([
        "-sS",
        "--fail-with-body",
        "--max-time",
        "90",
        "-X",
        "POST",
        "--data-binary",
        "@-",
        "-H",
        "Content-Type: application/json",
    ]);
    for (k, v) in headers {
        cmd.arg("-H").arg(format!("{}: {}", k, v));
    }
    cmd.arg(url);
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn().map_err(|e| format!("не удалось запустить curl: {e}"))?;
    child
        .stdin
        .as_mut()
        .ok_or_else(|| "не удалось открыть stdin для curl".to_string())?
        .write_all(body.to_string().as_bytes())
        .map_err(|e| format!("не удалось передать запрос: {e}"))?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if !out.status.success() {
        let detail = if !stdout.trim().is_empty() {
            stdout.trim().chars().take(240).collect::<String>()
        } else if !stderr.trim().is_empty() {
            stderr.trim().to_string()
        } else {
            "пустой ответ".to_string()
        };
        return Err(format!("HTTP ошибка: {}", detail));
    }
    serde_json::from_str(&stdout).map_err(|e| format!("ответ не JSON: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_routes_models() {
        assert_eq!(provider_of(None), "builtin");
        assert_eq!(provider_of(Some("uncanny-local")), "builtin");
        assert_eq!(provider_of(Some("gemini-2.5-flash")), "gemini");
        assert_eq!(provider_of(Some("gpt-4.1-mini")), "openai");
        assert_eq!(provider_of(Some("ollama:qwen")), "ollama");
        assert_eq!(provider_of(Some("local-router")), "localrouter");
        assert_eq!(provider_of(Some("openrouter")), "localrouter");
    }

    #[test]
    fn builtin_controls_emotion_and_actions() {
        let reply = builtin_reply("покажи гнев").0;
        assert!(reply.contains("гнев") || !reply.is_empty());
        let (_, em, amp, _) = builtin_reply("покажи гнев");
        assert_eq!(em, Some("rage"));
        assert!(amp >= 0.9);
        let (_, _, _, action) = builtin_reply("открой настройки глаза");
        assert_eq!(action, Some("open_settings"));
        let (_, em, _, _) = builtin_reply("включи любовь");
        assert_eq!(em, Some("love"));
    }

    #[test]
    fn empty_prompt_is_rejected() {
        assert!(run("   ", None, Some("builtin")).is_err());
    }

    #[test]
    fn builtin_run_is_standalone_and_returns_emotion() {
        let out = run("покажи восторг", Some("s-test"), Some("builtin")).unwrap();
        assert_eq!(out["standalone"], true);
        assert_eq!(out["engine"], "uncanny-builtin");
        assert_eq!(out["emotion"], "awe");
        assert_eq!(out["session_id"], "s-test");
    }
}
