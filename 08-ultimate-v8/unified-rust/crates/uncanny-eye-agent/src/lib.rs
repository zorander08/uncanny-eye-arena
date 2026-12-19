//! UNCANNY EYE agent layer: a small, stateful command hub shared by the HTTP/SSE
//! daemon (`eye-daemon`) and the MCP stdio server (`eye-mcp`).
//!
//! The hub deliberately keeps the protocol plain JSON so any agent shell
//! (OpenCode fork, MCP client, shell script or browser UI) can drive the eye.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{SystemTime, UNIX_EPOCH};
use uncanny_eye_core::presets::BUILTIN_PRESETS;
use uncanny_eye_core::{AnatomyId, EmotionId, PupilShapeMode};

pub const DEFAULT_PORT: u16 = 47822;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GazeTarget {
    pub x: f32,
    pub y: f32,
    #[serde(default = "default_space")]
    pub space: String,
    #[serde(default)]
    pub speed: f32,
}

fn default_space() -> String {
    "normalized".into()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EyeState {
    pub state: String,
    pub emotion: String,
    pub intensity: f32,
    pub priority: u8,
    pub anatomy: String,
    pub iris: String,
    pub skin: String,
    pub organism: String,
    pub render: String,
    pub preset: Option<String>,
    pub behavior: String,
    pub gaze: Option<GazeTarget>,
    pub motion: Value,
    pub active_sequence: Option<String>,
    pub sequence_step: usize,
    pub sequence_total: usize,
    pub updated_ms: u64,
    pub command_count: u64,
}

impl Default for EyeState {
    fn default() -> Self {
        Self {
            state: "idle".into(),
            emotion: "neutral".into(),
            intensity: 0.65,
            priority: 10,
            anatomy: "masculine".into(),
            iris: "sapphire".into(),
            skin: "warm-olive".into(),
            organism: "opal".into(),
            render: "hd".into(),
            preset: None,
            behavior: "auto".into(),
            gaze: None,
            motion: json!({"preset": "natural"}),
            active_sequence: None,
            sequence_step: 0,
            sequence_total: 0,
            updated_ms: now_ms(),
            command_count: 0,
        }
    }
}

#[derive(Clone, Debug)]
struct SequenceRun {
    id: String,
    steps: VecDeque<Value>,
    next_due_ms: u64,
    step_index: usize,
    total: usize,
    cancel_on_user_input: bool,
}

#[derive(Debug, Clone)]
pub struct CommandOutcome {
    pub ok: bool,
    pub result: Value,
    pub error: Option<String>,
}

impl CommandOutcome {
    pub fn ok(result: Value) -> Self {
        Self { ok: true, result, error: None }
    }
    pub fn err(msg: impl Into<String>) -> Self {
        Self { ok: false, result: Value::Null, error: Some(msg.into()) }
    }
}

pub struct AgentHub {
    pub state: EyeState,
    listeners: Vec<Sender<String>>,
    sequence: Option<SequenceRun>,
    history: Vec<Value>,
}

impl Default for AgentHub {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentHub {
    pub fn new() -> Self {
        Self {
            state: EyeState::default(),
            listeners: Vec::new(),
            sequence: None,
            history: Vec::new(),
        }
    }

    pub fn subscribe(&mut self) -> Receiver<String> {
        let (tx, rx) = mpsc::channel();
        self.listeners.push(tx);
        rx
    }

    pub fn broadcast(&mut self, event: Value) {
        let line = event.to_string();
        self.listeners.retain(|tx| tx.send(line.clone()).is_ok());
    }

    fn touch(&mut self) {
        self.state.updated_ms = now_ms();
        self.state.command_count += 1;
    }

    pub fn manifest(&self) -> Value {
        let emotions: Vec<&'static str> = EmotionId::ALL.iter().map(|e| e.as_str()).collect();
        let anatomies: Vec<&'static str> = AnatomyId::ALL.iter().map(|a| a.as_str()).collect();
        let pupils: Vec<&'static str> = vec!["auto", "round", "ovoid", "slit", "w-bar", "diamond", "heart", "expressive"];
        let presets: Vec<Value> = BUILTIN_PRESETS
            .iter()
            .map(|p| json!({"id": p.id, "anatomy": p.anatomy.as_str(), "emotion": p.emotion.as_str(), "iris": p.iris, "skin": p.skin}))
            .collect();
        json!({
            "name": "uncanny-eye-agent",
            "engine": uncanny_eye_core::ENGINE_VERSION,
            "emotions": emotions,
            "anatomies": anatomies,
            "pupil_shapes": pupils,
            "presets": presets,
            "states": [
                {"id":"idle","emotion":"neutral","intensity":0.65,"priority":10,"behavior":"auto"},
                {"id":"listening","emotion":"curiosity","intensity":0.72,"priority":40,"behavior":"follow"},
                {"id":"thinking","emotion":"focus","intensity":0.82,"priority":40,"behavior":"stare"},
                {"id":"coding","emotion":"hunt","intensity":0.78,"priority":45,"behavior":"auto"},
                {"id":"speaking","emotion":"neutral","intensity":0.88,"priority":40,"behavior":"auto"},
                {"id":"success","emotion":"awe","intensity":0.78,"priority":60,"behavior":"auto"},
                {"id":"error","emotion":"fear","intensity":0.72,"priority":85,"behavior":"follow"},
                {"id":"sleep","emotion":"dream","intensity":0.60,"priority":5,"behavior":"auto"}
            ],
            "protocol": {
                "transport": "HTTP JSON + SSE /events; MCP stdio proxy",
                "command": {"cmd": "set_state|set_emotion|set_intensity|pulse|look_at|blink|tear|startle|poke|set_preset|set_appearance|set_motion|play_sequence|interrupt|reset|get_state|get_manifest"},
                "state": "see /state"
            }
        })
    }

    pub fn state_json(&self) -> Value {
        serde_json::to_value(&self.state).unwrap_or(Value::Null)
    }

    fn normalize_emotion(&self, raw: &str) -> Result<String, String> {
        EmotionId::from_str_name(raw)
            .map(|e| e.as_str().to_string())
            .ok_or_else(|| format!("unknown emotion `{raw}`"))
    }

    fn state_preset(state: &str) -> Option<(&'static str, &'static str, f32, u8, &'static str)> {
        match state {
            "idle" => Some(("normal", "neutral", 0.65, 10, "auto")),
            "listening" => Some(("listening", "curiosity", 0.72, 40, "follow")),
            "thinking" => Some(("thinking", "focus", 0.82, 40, "stare")),
            "coding" => Some(("coding", "hunt", 0.78, 45, "auto")),
            "speaking" => Some(("speaking", "neutral", 0.88, 40, "auto")),
            "success" => Some(("success", "awe", 0.78, 60, "auto")),
            "error" => Some(("error", "fear", 0.72, 85, "follow")),
            "sleep" => Some(("sleep", "dream", 0.60, 5, "auto")),
            _ => None,
        }
    }

    fn fail(&mut self, cmd: &str, msg: impl Into<String>) -> CommandOutcome {
        let msg = msg.into();
        self.broadcast(json!({"event":"command_error","cmd":cmd,"error":msg,"time_ms":now_ms()}));
        CommandOutcome::err(msg)
    }

    pub fn apply_command(&mut self, mut value: Value) -> CommandOutcome {
        if let Some(obj) = value.as_object_mut() {
            if !obj.contains_key("cmd") {
                if let Some(c) = obj.get("command").or_else(|| obj.get("action")).cloned() {
                    obj.insert("cmd".into(), c);
                } else if obj.contains_key("state") {
                    obj.insert("cmd".into(), Value::String("set_state".into()));
                } else if obj.contains_key("emotion") {
                    obj.insert("cmd".into(), Value::String("set_emotion".into()));
                }
            }
        }
        let cmd = value
            .get("cmd")
            .or_else(|| value.get("command"))
            .or_else(|| value.get("action"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();

        let outcome = match cmd.as_str() {
            "get_state" | "state" | "status" => CommandOutcome::ok(self.state_json()),
            "get_manifest" | "manifest" => CommandOutcome::ok(self.manifest()),
            "set_state" => self.cmd_set_state(&value),
            "set_emotion" | "emotion" => self.cmd_set_emotion(&value),
            "set_intensity" | "intensity" => self.cmd_set_intensity(&value),
            "pulse" | "pulse_emotion" => self.cmd_pulse(&value),
            "look_at" | "gaze" => self.cmd_look_at(&value),
            "blink" => self.cmd_blink(&value),
            "tear" | "tears" => self.cmd_tear(&value),
            "startle" => self.cmd_startle(&value),
            "poke" => self.cmd_poke(&value),
            "set_preset" | "preset" => self.cmd_set_preset(&value),
            "set_appearance" | "appearance" => self.cmd_set_appearance(&value),
            "set_motion" | "motion" => self.cmd_set_motion(&value),
            "play_sequence" | "sequence" => self.cmd_play_sequence(&value),
            "interrupt" | "cancel" => self.cmd_interrupt(&value),
            "reset" => {
                let keep_state = value.get("keep_state").and_then(Value::as_bool).unwrap_or(false);
                let st = if keep_state { self.state.state.clone() } else { "idle".into() };
                self.sequence = None;
                self.state = EyeState::default();
                if keep_state {
                    self.state.state = st;
                }
                self.touch();
                self.broadcast(json!({"event":"state_changed","state":self.state_json(),"reason":"reset","time_ms":now_ms()}));
                CommandOutcome::ok(json!({"state": self.state_json()}))
            }
            _ => self.fail(&cmd, format!("unknown command `{cmd}`")),
        };

        if outcome.ok && !matches!(cmd.as_str(), "get_state" | "get_manifest" | "state" | "status" | "manifest") {
            self.touch();
            let rec = json!({"cmd":cmd,"args":value,"time_ms":now_ms()});
            self.history.push(rec);
            if self.history.len() > 64 {
                self.history.remove(0);
            }
            self.broadcast(json!({"event":"command","cmd":cmd,"result":outcome.result,"state":self.state_json(),"time_ms":now_ms()}));
        }
        outcome
    }

    fn cmd_set_state(&mut self, v: &Value) -> CommandOutcome {
        let raw = v.get("state").and_then(Value::as_str).unwrap_or("").trim().to_ascii_lowercase();
        let Some((canon, emotion, mut intensity, priority, behavior)) = Self::state_preset(&raw) else {
            return self.fail("set_state", format!("unknown state `{raw}`; use idle|listening|thinking|coding|speaking|success|error|sleep"));
        };
        if let Some(i) = v.get("intensity").and_then(Value::as_f64) {
            intensity = (i as f32).clamp(0.0, 1.0);
        }
        let p = v.get("priority").and_then(Value::as_u64).map(|x| x.min(100) as u8).unwrap_or(priority);
        self.state.state = canon.into();
        self.state.emotion = emotion.into();
        self.state.intensity = intensity;
        self.state.priority = p;
        self.state.behavior = behavior.into();
        self.state.gaze = None;
        self.state.updated_ms = now_ms();
        let just = json!({"event":"state_changed","state":self.state_json(),"time_ms":now_ms()});
        self.broadcast(just);
        CommandOutcome::ok(json!({"state": self.state_json(), "emotion": self.state.emotion, "intensity": self.state.intensity}))
    }

    fn cmd_set_emotion(&mut self, v: &Value) -> CommandOutcome {
        let raw = v.get("emotion").or_else(|| v.get("name")).and_then(Value::as_str).unwrap_or("");
        let Some(emotion) = EmotionId::from_str_name(raw).map(|e| e.as_str().to_string()) else {
            return self.fail("set_emotion", format!("unknown emotion `{raw}`"));
        };
        let intensity = v.get("intensity").and_then(Value::as_f64).map(|x| (x as f32).clamp(0.0, 1.0));
        self.state.emotion = emotion.clone();
        if let Some(i) = intensity {
            self.state.intensity = i;
        }
        self.state.state = "manual".into();
        self.state.priority = v.get("priority").and_then(Value::as_u64).map(|x| x.min(100) as u8).unwrap_or(70);
        self.state.updated_ms = now_ms();
        let just = json!({"event":"emotion_changed","emotion":emotion,"intensity":self.state.intensity,"time_ms":now_ms()});
        self.broadcast(just);
        CommandOutcome::ok(json!({"emotion": self.state.emotion, "intensity": self.state.intensity}))
    }

    fn cmd_set_intensity(&mut self, v: &Value) -> CommandOutcome {
        let Some(x) = v.get("intensity").or_else(|| v.get("value")).and_then(Value::as_f64) else {
            return self.fail("set_intensity", "intensity is required");
        };
        self.state.intensity = (x as f32).clamp(0.0, 1.0);
        self.state.updated_ms = now_ms();
        self.broadcast(json!({"event":"intensity_changed","intensity":self.state.intensity,"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"intensity": self.state.intensity}))
    }

    fn cmd_pulse(&mut self, v: &Value) -> CommandOutcome {
        let raw = v.get("emotion").and_then(Value::as_str).unwrap_or("shock");
        let Some(emotion) = EmotionId::from_str_name(raw).map(|e| e.as_str().to_string()) else {
            return self.fail("pulse", format!("unknown emotion `{raw}`"));
        };
        let intensity = v.get("intensity").or_else(|| v.get("strength")).and_then(Value::as_f64).unwrap_or(0.85).clamp(0.0, 1.0) as f32;
        let duration_ms = v.get("duration_ms").and_then(Value::as_u64).unwrap_or(900);
        let priority = v.get("priority").and_then(Value::as_u64).map(|x| x.min(100) as u8).unwrap_or(55);
        self.broadcast(json!({"event":"pulse","emotion":emotion,"intensity":intensity,"duration_ms":duration_ms,"priority":priority,"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"pulse": {"emotion": emotion, "intensity": intensity, "duration_ms": duration_ms}}))
    }

    fn cmd_look_at(&mut self, v: &Value) -> CommandOutcome {
        let x = v.get("x").and_then(Value::as_f64).unwrap_or(0.0) as f32;
        let y = v.get("y").and_then(Value::as_f64).unwrap_or(0.0) as f32;
        let space = v.get("space").and_then(Value::as_str).unwrap_or("normalized").to_string();
        let speed = v.get("speed").and_then(Value::as_f64).unwrap_or(1.0) as f32;
        let target = GazeTarget { x, y, space, speed };
        self.state.gaze = Some(target.clone());
        self.state.updated_ms = now_ms();
        self.broadcast(json!({"event":"gaze_changed","gaze":target,"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"gaze": self.state.gaze}))
    }

    fn cmd_blink(&mut self, v: &Value) -> CommandOutcome {
        let count = v.get("count").and_then(Value::as_u64).unwrap_or(1).clamp(1, 5);
        let speed = v.get("speed").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.25, 3.0);
        self.broadcast(json!({"event":"blink","count":count,"speed":speed,"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"blink": {"count": count, "speed": speed}}))
    }

    fn cmd_tear(&mut self, v: &Value) -> CommandOutcome {
        let level = v.get("level").and_then(Value::as_f64).unwrap_or(0.7).clamp(0.0, 1.0);
        let rate = v.get("rate").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.1, 4.0);
        self.broadcast(json!({"event":"tear","level":level,"rate":rate,"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"tear": {"level": level, "rate": rate}}))
    }

    fn cmd_startle(&mut self, v: &Value) -> CommandOutcome {
        let intensity = v.get("intensity").and_then(Value::as_f64).unwrap_or(0.9).clamp(0.0, 1.0);
        self.broadcast(json!({"event":"startle","intensity":intensity,"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"startle": {"intensity": intensity}}))
    }

    fn cmd_poke(&mut self, _v: &Value) -> CommandOutcome {
        self.broadcast(json!({"event":"poke","time_ms":now_ms()}));
        CommandOutcome::ok(json!({"poke": true}))
    }

    fn cmd_set_preset(&mut self, v: &Value) -> CommandOutcome {
        let id = v.get("preset").or_else(|| v.get("id")).and_then(Value::as_str).unwrap_or("");
        let Some(p) = BUILTIN_PRESETS.iter().find(|p| p.id == id) else {
            return self.fail("set_preset", format!("unknown preset `{id}`"));
        };
        self.state.preset = Some(p.id.into());
        self.state.anatomy = p.anatomy.as_str().into();
        self.state.emotion = p.emotion.as_str().into();
        self.state.iris = p.iris.into();
        self.state.skin = p.skin.into();
        self.state.organism = p.organism.into();
        self.state.updated_ms = now_ms();
        self.broadcast(json!({"event":"preset_changed","preset":p.id,"anatomy":self.state.anatomy,"emotion":self.state.emotion,"iris":self.state.iris,"skin":self.state.skin,"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"preset": p.id, "anatomy": p.anatomy.as_str(), "emotion": p.emotion.as_str()}))
    }

    fn cmd_set_appearance(&mut self, v: &Value) -> CommandOutcome {
        if let Some(a) = v.get("anatomy").and_then(Value::as_str) {
            let Some(an) = AnatomyId::from_str_name(a) else {
                return self.fail("set_appearance", format!("unknown anatomy `{a}`"));
            };
            self.state.anatomy = an.as_str().into();
        }
        if let Some(i) = v.get("iris").and_then(Value::as_str) { self.state.iris = i.into(); }
        if let Some(s) = v.get("skin").and_then(Value::as_str) { self.state.skin = s.into(); }
        if let Some(o) = v.get("organism").and_then(Value::as_str) { self.state.organism = o.into(); }
        if let Some(r) = v.get("render").or_else(|| v.get("render_mode")).and_then(Value::as_str) { self.state.render = r.into(); }
        if let Some(p) = v.get("pupil_shape").and_then(Value::as_str) {
            let Some(pm) = PupilShapeMode::from_str_name(p) else {
                return self.fail("set_appearance", format!("unknown pupil_shape `{p}`"));
            };
            let name = match pm {
                PupilShapeMode::Auto => "auto",
                PupilShapeMode::Round => "round",
                PupilShapeMode::Ovoid => "ovoid",
                PupilShapeMode::Slit => "slit",
                PupilShapeMode::WBar => "w-bar",
                PupilShapeMode::Diamond => "diamond",
                PupilShapeMode::Heart => "heart",
                PupilShapeMode::Expressive => "expressive",
            };
            self.state.motion["pupil_shape"] = json!(name);
        }
        self.state.updated_ms = now_ms();
        self.broadcast(json!({"event":"appearance_changed","state":self.state_json(),"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"appearance": {"anatomy": self.state.anatomy, "iris": self.state.iris, "skin": self.state.skin, "organism": self.state.organism, "render": self.state.render}}))
    }

    fn cmd_set_motion(&mut self, v: &Value) -> CommandOutcome {
        let motion = v.get("motion").cloned().unwrap_or_else(|| {
            let mut o = v.clone();
            if let Some(map) = o.as_object_mut() {
                map.remove("cmd");
            }
            o
        });
        if let Value::Object(ref mut map) = self.state.motion {
            if let Value::Object(src) = motion.clone() {
                for (k, val) in src {
                    map.insert(k, val);
                }
            } else {
                self.state.motion = motion;
            }
        } else {
            self.state.motion = motion;
        }
        self.state.updated_ms = now_ms();
        self.broadcast(json!({"event":"motion_changed","motion":self.state.motion,"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"motion": self.state.motion}))
    }

    fn cmd_play_sequence(&mut self, v: &Value) -> CommandOutcome {
        let id = v.get("sequence_id").or_else(|| v.get("id")).and_then(Value::as_str).unwrap_or("sequence").to_string();
        let Some(steps) = v.get("steps").and_then(Value::as_array) else {
            return self.fail("play_sequence", "steps[] is required");
        };
        if steps.is_empty() {
            return self.fail("play_sequence", "steps[] must not be empty");
        }
        let total = steps.len();
        let cancel = v.get("cancel_on_user_input").and_then(Value::as_bool).unwrap_or(true);
        let mut q = VecDeque::new();
        for s in steps { q.push_back(s.clone()); }
        let mut run = SequenceRun {
            id: id.clone(),
            steps: q,
            next_due_ms: now_ms(),
            step_index: 0,
            total,
            cancel_on_user_input: cancel,
        };
        // schedule first step delay outside tick: emit immediately on next tick
        run.next_due_ms = now_ms();
        self.sequence = Some(run);
        self.state.active_sequence = Some(id.clone());
        self.state.sequence_step = 0;
        self.state.sequence_total = total;
        self.state.updated_ms = now_ms();
        self.broadcast(json!({"event":"sequence_started","sequence_id":id,"steps":total,"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"sequence_id": id, "steps": total}))
    }

    fn cmd_interrupt(&mut self, v: &Value) -> CommandOutcome {
        let mode = v.get("mode").and_then(Value::as_str).unwrap_or("hard");
        let fallback = v.get("fallback_state").and_then(Value::as_str);
        let had = self.sequence.take();
        self.state.active_sequence = None;
        self.state.sequence_step = 0;
        self.state.sequence_total = 0;
        if let Some(st) = fallback {
            if Self::state_preset(&st.to_ascii_lowercase()).is_some() {
                let _ = self.cmd_set_state(&json!({"state": st}));
            }
        }
        self.state.updated_ms = now_ms();
        self.broadcast(json!({"event":"interrupted","mode":mode,"had_sequence":had.is_some(),"time_ms":now_ms()}));
        CommandOutcome::ok(json!({"interrupted": true, "mode": mode}))
    }

    /// Advance scheduled sequences. Call every ~10–20 ms from the daemon loop.
    pub fn tick(&mut self, now: u64) -> Vec<Value> {
        let mut events = Vec::new();
        let run = match self.sequence.take() {
            Some(r) => r,
            None => return events,
        };
        let mut run = run;
        if now >= run.next_due_ms {
            if let Some(step) = run.steps.pop_front() {
                let mut cmd = step.clone();
                let delay = cmd.get("delay_ms").and_then(Value::as_u64).unwrap_or(0);
                if let Some(obj) = cmd.as_object_mut() {
                    obj.remove("delay_ms");
                }
                let outcome = self.apply_command(cmd);
                self.state.sequence_step = run.step_index + 1;
                events.push(json!({"event":"sequence_step","sequence_id":run.id,"step":run.step_index,"ok":outcome.ok,"result":outcome.result,"time_ms":now}));
                run.step_index += 1;
                if run.steps.is_empty() {
                    self.state.active_sequence = None;
                    self.state.sequence_step = 0;
                    self.state.sequence_total = 0;
                    events.push(json!({"event":"sequence_finished","sequence_id":run.id,"steps":run.total,"time_ms":now}));
                } else {
                    run.next_due_ms = now + delay.max(1);
                    self.sequence = Some(run);
                }
            }
        } else {
            self.sequence = Some(run);
        }
        for e in &events { self.broadcast(e.clone()); }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_and_state_are_valid() {
        let hub = AgentHub::new();
        let m = hub.manifest();
        assert_eq!(m["emotions"].as_array().unwrap().len(), 15);
        assert_eq!(m["presets"].as_array().unwrap().len(), 16);
        assert_eq!(hub.state_json()["emotion"], "neutral");
    }

    #[test]
    fn state_and_emotion_commands_update_hub() {
        let mut hub = AgentHub::new();
        let r = hub.apply_command(json!({"cmd":"set_state","state":"thinking"}));
        assert!(r.ok);
        assert_eq!(hub.state.state, "thinking");
        assert_eq!(hub.state.emotion, "focus");
        let r = hub.apply_command(json!({"emotion":"hunt","intensity":0.5}));
        assert!(r.ok);
        assert_eq!(hub.state.emotion, "hunt");
        assert!((hub.state.intensity - 0.5).abs() < 1e-6);
        assert!(hub.apply_command(json!({"cmd":"set_emotion","emotion":"nope"})).error.is_some());
    }

    #[test]
    fn sequence_runs_and_finishes() {
        let mut hub = AgentHub::new();
        let rx = hub.subscribe();
        let r = hub.apply_command(json!({"cmd":"play_sequence","sequence_id":"demo","steps":[{"cmd":"set_emotion","emotion":"focus"},{"delay_ms":5,"cmd":"set_emotion","emotion":"awe"}]}));
        assert!(r.ok);
        hub.tick(now_ms());
        let mut got_final = false;
        for _ in 0..10 {
            hub.tick(now_ms() + 100);
            if hub.state.active_sequence.is_none() { got_final = true; break; }
        }
        assert!(got_final);
        assert_eq!(hub.state.emotion, "awe");
        let lines: Vec<String> = rx.try_iter().collect();
        assert!(lines.iter().any(|l| l.contains("sequence_finished")));
    }
}
