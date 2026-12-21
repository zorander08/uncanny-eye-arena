//! Unified high-level `EyeEngine` controller combining config, deterministic PRNG,
//! animation, rendering, CLI command interpreter, and static preview snapshots.

use crate::anatomy::AnatomyAssets;
use crate::animation::{build_static_pose, AnimationEngine};
use crate::config::{AnatomyParams, EyeConfig, SkinAdjust};
use crate::math::{clamp, Rng};
use crate::palettes::{find_iris, find_organism, find_skin};
use crate::presets::apply_builtin_preset;
use crate::renderer::EyeRenderer;
use crate::types::{
    AnatomyId, BehaviorModeId, CellFillMode, ColorModeId, EmotionId, EyePose, PupilShapeMode,
    RenderModeId, RenderView,
};

#[derive(Clone, Debug)]
pub struct CommandResult {
    pub ok: bool,
    pub message: String,
    pub action: Option<&'static str>,
}

/// Complete self-contained UNCANNY EYE engine owned by Rust (used by both WASM and CLI).
pub struct EyeEngine {
    pub config: EyeConfig,
    pub animation: AnimationEngine,
    pub renderer: EyeRenderer,
    pub preview_renderer: EyeRenderer,
    pub assets: AnatomyAssets,
    pub rng: Rng,
    pub last_pose: EyePose,
    pub paused: bool,
    last_ansi: String,
    last_text: String,
    last_cmd_msg: String,
}

impl Default for EyeEngine {
    fn default() -> Self {
        Self::new(EyeConfig::default())
    }
}

impl EyeEngine {
    pub fn new(mut config: EyeConfig) -> Self {
        config.sanitize();
        let seed = config.seed;
        let last_pose = build_static_pose(&config, 0.0);
        let mut animation = AnimationEngine::new();
        animation
            .emotions
            .set_emotion(config.emotion, Some(config.intensity));
        animation.sync_expression(&last_pose);
        animation.emotions.snap_to_target();
        let mut engine = Self {
            config,
            animation,
            renderer: EyeRenderer::new(),
            preview_renderer: EyeRenderer::new(),
            assets: AnatomyAssets::new(),
            rng: Rng::new(seed),
            last_pose,
            paused: false,
            last_ansi: String::new(),
            last_text: String::new(),
            last_cmd_msg: String::new(),
        };
        if engine.config.emotion != EmotionId::Neutral {
            engine.set_emotion(engine.config.emotion, None);
        }
        engine
    }

    pub fn reseed(&mut self, seed: u32) {
        self.config.seed = seed;
        self.rng = Rng::new(seed);
    }

    pub fn set_anatomy(&mut self, anatomy: AnatomyId, apply_look: bool) {
        self.config.anatomy = anatomy;
        if apply_look && self.config.sync_anatomy_look {
            self.config.iris = self.config.profile_iris[anatomy as usize];
            if anatomy.is_human() {
                self.config.skin = self.config.profile_skin[anatomy as usize];
            }
        }
        self.config.sanitize();
    }

    pub fn reset_anatomy(&mut self, anatomy: AnatomyId) {
        self.config.params[anatomy as usize] = AnatomyParams::default_for(anatomy);
    }

    pub fn set_emotion(&mut self, emotion: EmotionId, intensity: Option<f32>) {
        self.config.emotion = emotion;
        if let Some(i) = intensity {
            self.config.intensity = clamp(i, 0.0, 1.0);
        }
        let changed=self.animation
            .emotions
            .set_emotion(emotion, Some(self.config.intensity));
        self.refresh_expression();
        if changed {
            self.animation.behavior.on_emotion_change(
                self.animation.time,
                emotion,
                self.animation.yaw,
                self.animation.pitch,
                &mut self.rng,
            );
        }
    }

    fn refresh_expression(&mut self) {
        self.animation.emotions.set_intensity(self.config.intensity);
        if !self.paused {return;}
        self.animation.interrupt_expression();
        self.animation.emotions.snap_to_target();
        let pose = build_static_pose(&self.config, self.animation.time);
        self.animation.sync_expression(&pose);
        if !self.animation.behavior.directed() {
            self.last_pose.yaw = pose.yaw;
            self.last_pose.pitch = pose.pitch;
        }
        self.last_pose.pupil = pose.pupil;
        self.last_pose.lid = pose.lid;
        self.last_pose.intensity = self.config.intensity;
        self.last_pose.profile = self.animation.emotions.current;
        self.last_pose.tears = pose.tears;
    }

    pub fn set_intensity(&mut self, value: f32) {
        self.config.intensity = clamp(value, 0.0, 1.0);
        self.refresh_expression();
    }

    pub fn pulse_emotion(&mut self, emotion: EmotionId, strength: f32, decay_sec: f32) {
        self.animation.emotions.pulse(emotion, strength, decay_sec);
        self.last_pose.profile = self.animation.emotions.current;
    }

    pub fn set_behavior(&mut self, mode: BehaviorModeId) {
        self.config.behavior = mode;
        self.animation
            .behavior
            .on_mode_change(self.animation.time, mode);
    }

    pub fn notice_pointer(&mut self, nx: f32, ny: f32) {
        let yaw = clamp(nx, -1.05, 1.05) * 0.68;
        let pitch = clamp(ny, -1.05, 1.05) * 0.44;
        self.animation.behavior.notice_cursor(
            self.animation.time,
            yaw,
            pitch,
            self.config.behavior,
            &mut self.rng,
        );
    }

    pub fn notice_typing(&mut self, len: usize) {
        self.animation
            .behavior
            .notice_typing(self.animation.time, len, &mut self.rng);
    }

    pub fn look_at(&mut self, yaw: f32, pitch: f32, duration: f32, pin: bool) {
        self.animation.behavior.look_at(
            self.animation.time,
            yaw,
            pitch,
            self.animation.yaw,
            self.animation.pitch,
            duration,
            "смотрит в заданную точку",
            pin,
            &mut self.rng,
        );
    }

    pub fn clear_gaze(&mut self) {
        self.animation.behavior.clear_manual();
    }

    pub fn blink(&mut self, depth: f32, slow: f32, double: bool) {
        if double {
            self.animation.double_blink(&mut self.rng);
        } else {
            self.animation.blink(depth, slow, &mut self.rng);
        }
    }


    pub fn startle(&mut self, intensity: f32) {
        let k = clamp(intensity, 0.2, 1.0);
        self.animation.flinch_stimulus(k * 0.9, k * 0.85);
        self.animation.emotions.pulse(EmotionId::Shock, k, 1.15);
    }

    pub fn poke(&mut self) {
        self.animation.flinch_stimulus(1.0, 0.95);
        self.animation.reflex_blink(1.0, &mut self.rng);
        self.animation.emotions.pulse(EmotionId::Shock, 0.82, 0.85);
        self.animation.behavior.activity = "отшатнулся от касания";
    }

    pub fn trigger_tear(&mut self) {
        self.animation.tear_pool = self.animation.tear_pool.max(0.75);
        self.animation.spawn_tear(&mut self.rng);
    }

    pub fn reboot(&mut self) {
        self.animation.reboot();
    }

    pub fn reset(&mut self) {
        self.config = EyeConfig::default();
        self.rng = Rng::new(self.config.seed);
        self.animation = AnimationEngine::new();
        self.animation.skip_boot();
        self.animation
            .emotions
            .set_emotion(self.config.emotion, Some(self.config.intensity));
        self.last_pose = build_static_pose(&self.config, self.animation.time);
    }

    pub fn apply_preset(&mut self, id: &str) -> bool {
        if apply_builtin_preset(&mut self.config, id) {
            let em = self.config.emotion;
            let inten = self.config.intensity;
            self.set_emotion(em, Some(inten));
            true
        } else {
            false
        }
    }

    pub fn step(&mut self, dt: f32) -> &EyePose {
        if !self.paused && dt.is_finite() && dt > 0.0 {
            let tears = core::mem::take(&mut self.last_pose.tears);
            let (pose, decayed) = self.animation.step_reusing(dt, &self.config, &mut self.rng, tears);
            if decayed {
                self.config.emotion = EmotionId::Neutral;
                self.config.intensity = 0.9;
            }
            self.last_pose = pose;
        }
        &self.last_pose
    }

    pub fn shade(&mut self, cols: usize, rows: usize, view: RenderView) {
        self.renderer.shade(
            cols,
            rows,
            view,
            &self.last_pose,
            &self.config,
            &self.assets,
        );
    }

    /// Renders a static deterministic snapshot into `self.preview_renderer` (without touching live state).
    pub fn render_static_preview(
        &mut self,
        preview_cfg: &EyeConfig,
        w: usize,
        h: usize,
        zoom: f32,
    ) {
        let mut cfg = preview_cfg.clone();
        cfg.render_mode = RenderModeId::Pixel;
        cfg.pixel_mode = crate::types::PixelSubMode::HalfBlock;
        cfg.pixel_smoothing = false;
        cfg.sanitize();
        let pose = build_static_pose(&cfg, 0.25);
        let cw = 1.0f32;
        let ch = 2.0f32;
        let cols = w.max(16);
        let rows = (h / 2).max(8);
        let view = RenderView {
            w: cols as f32,
            h: (rows * 2) as f32,
            cell_w: cw,
            cell_h: ch,
            zoom,
        };
        self.preview_renderer
            .shade(cols, rows, view, &pose, &cfg, &self.assets);
    }

    pub fn render_static_frame(&mut self, cols: usize, rows: usize, view: RenderView, time: f32) {
        let pose = build_static_pose(&self.config, time);
        self.last_pose = pose;
        self.renderer.shade(
            cols,
            rows,
            view,
            &self.last_pose,
            &self.config,
            &self.assets,
        );
    }

    pub fn export_ansi(&mut self, mode: ColorModeId) -> &str {
        self.last_ansi = self.renderer.to_ansi(mode);
        &self.last_ansi
    }

    pub fn export_text(&mut self) -> &str {
        self.last_text = self.renderer.to_text();
        &self.last_text
    }

    pub fn last_command_message(&self) -> &str {
        &self.last_cmd_msg
    }

    /// Executes a console / agent command (compatible with all 3 original projects).
    pub fn execute_command(&mut self, raw: &str) -> CommandResult {
        let input = raw.trim();
        if input.is_empty() {
            return self.finish_cmd(true, String::new(), None);
        }
        let parts: Vec<&str> = input.split_whitespace().collect();
        let cmd = parts[0].to_ascii_lowercase();
        let rest = if parts.len() > 1 {
            parts[1..].join(" ")
        } else {
            String::new()
        };

        match cmd.as_str() {
            "help" | "?" => self.finish_cmd(
                true,
                "Команды: anatomy <entity|masculine|feminine>, emotion <name> [0..1], render <ascii|dense|punctuation|extended|alphanumeric|etching|custom|fullcolor-ascii|pixel>, color <mode>, fill <void|veil|solid>, iris <id>, skin <id>, skin-reset, organism <id>, pupil <auto|round|slit|w-bar|diamond|heart>, heart <on|off|size N|glow N>, look <left|right|up|down|center|yaw pitch>, blink, tear, startle, poke, preset <id>, seed <n>, pause, resume, reset, snapshot, ansi, text, api".to_string(),
                None,
            ),
            "anatomy" | "model" | "profile" => {
                if let Some(a) = AnatomyId::from_str_name(&rest) {
                    self.set_anatomy(a, true);
                    self.finish_cmd(true, format!("Профиль переключён на {}.", a.as_str()), None)
                } else {
                    self.finish_cmd(false, "Укажите: entity, masculine или feminine.".to_string(), None)
                }
            }
            "emotion" | "mood" | "feel" => {
                if let Some(tok) = parts.get(1) {
                    if let Some(em) = EmotionId::from_str_name(tok) {
                        let inten = parts.get(2).and_then(|s| s.parse::<f32>().ok());
                        self.set_emotion(em, inten.map(|v| if v > 1.0 { v / 100.0 } else { v }));
                        return self.finish_cmd(true, format!("Эмоция: {} ({:.0}%).", em.as_str(), self.config.intensity * 100.0), None);
                    }
                }
                self.finish_cmd(false, "Доступны: neutral, shock, love, strongly-in-love, rage, fear, focus, disgust, sadness, sleepy, hunt, dream, curiosity, suspicion, awe.".to_string(), None)
            }
            "intensity" => {
                if let Some(v) = parts.get(1).and_then(|s| s.parse::<f32>().ok()) {
                    let norm = if v > 1.0 { v * 0.01 } else { v };
                    self.config.intensity = clamp(norm, 0.0, 1.0);
                    self.set_intensity(self.config.intensity);
                    self.finish_cmd(true, format!("Интенсивность: {:.0}%.", self.config.intensity * 100.0), None)
                } else {
                    self.finish_cmd(false, "Укажите число 0..1 (или 0..100).".to_string(), None)
                }
            }
            "render" | "style" | "mode" => {
                if let Some(rm) = RenderModeId::from_str_name(&rest) {
                    self.config.render_mode = rm;
                    self.finish_cmd(true, format!("Режим рендеринга: {}.", rm.as_str()), None)
                } else {
                    self.finish_cmd(false, "Доступны: ascii, dense, punctuation, extended, alphanumeric, etching, custom, fullcolor-ascii, pixel.".to_string(), None)
                }
            }
            "pixel" => {
                self.config.render_mode = RenderModeId::Pixel;
                if rest.eq_ignore_ascii_case("hd") {
                    self.config.pixel_mode = crate::types::PixelSubMode::Hd;
                } else if rest.eq_ignore_ascii_case("halfblock") {
                    self.config.pixel_mode = crate::types::PixelSubMode::HalfBlock;
                }
                self.finish_cmd(true, "Включён Pixel RGB.".to_string(), None)
            }
            "color" | "palette" => {
                if let Some(cm) = ColorModeId::from_str_name(&rest) {
                    self.config.color_mode = cm;
                    self.finish_cmd(true, format!("Цветовой режим: {}.", cm.as_str()), None)
                } else {
                    self.finish_cmd(false, "Неизвестная цветовая палитра.".to_string(), None)
                }
            }
            "fill" => {
                if let Some(fm) = CellFillMode::from_str_name(&rest) {
                    self.config.cell_fill = fm;
                    self.finish_cmd(true, format!("Заливка ячеек: {rest}."), None)
                } else {
                    self.finish_cmd(false, "Укажите: void, veil или solid.".to_string(), None)
                }
            }
            "iris" => {
                if let Some(idx) = find_iris(&rest) {
                    self.config.iris = idx;
                    self.config.profile_iris[self.config.anatomy as usize] = idx;
                    self.finish_cmd(true, format!("Радужка: {rest}."), None)
                } else {
                    self.finish_cmd(false, format!("Радужка «{rest}» не найдена."), None)
                }
            }
            "skin" => {
                if let Some(idx) = find_skin(&rest) {
                    self.config.skin = idx;
                    self.config.profile_skin[self.config.anatomy as usize] = idx;
                    self.finish_cmd(true, format!("Оттенок кожи: {rest}."), None)
                } else {
                    self.finish_cmd(false, format!("Оттенок кожи «{rest}» не найден."), None)
                }
            }
            "skin-reset" => {
                self.config.skin_adjust = SkinAdjust::default();
                self.finish_cmd(true, "Настройки оттенка кожи сброшены.".to_string(), None)
            }
            "organism" => {
                if let Some(idx) = find_organism(&rest) {
                    self.config.organism = idx;
                    self.finish_cmd(true, format!("Организм: {rest}."), None)
                } else {
                    self.finish_cmd(false, format!("Палитра «{rest}» не найдена."), None)
                }
            }
            "pupil" => {
                if let Some(ps) = PupilShapeMode::from_str_name(&rest) {
                    self.config.active_params_mut().pupil_shape = ps;
                    self.finish_cmd(true, format!("Форма зрачка: {rest}."), None)
                } else {
                    self.finish_cmd(false, "Доступны: auto, round, ovoid, slit, w-bar, diamond, heart.".to_string(), None)
                }
            }
            "heart" => {
                match parts.get(1).map(|s| s.to_ascii_lowercase()).as_deref() {
                    Some("on") | Some("enable") => {
                        self.config.heart.enabled = true;
                        self.finish_cmd(true, "Сердцевидный зрачок включён.".to_string(), None)
                    }
                    Some("off") | Some("disable") => {
                        self.config.heart.enabled = false;
                        self.finish_cmd(true, "Сердцевидный зрачок выключен.".to_string(), None)
                    }
                    Some("size") => {
                        if let Some(v) = parts.get(2).and_then(|s| s.parse::<f32>().ok()) {
                            self.config.heart.size = clamp(v, 0.22, 0.84);
                            return self.finish_cmd(true, format!("Размер сердца: {:.2}.", self.config.heart.size), None);
                        }
                        self.finish_cmd(false, "Укажите размер 0.22..0.84.".to_string(), None)
                    }
                    Some("glow") => {
                        if let Some(v) = parts.get(2).and_then(|s| s.parse::<f32>().ok()) {
                            self.config.heart.glow = clamp(v, 0.0, 2.0);
                            return self.finish_cmd(true, format!("Свечение сердца: {:.2}.", self.config.heart.glow), None);
                        }
                        self.finish_cmd(false, "Укажите свечение 0..2.".to_string(), None)
                    }
                    _ => self.finish_cmd(false, "Используйте: heart <on|off|size N|glow N>.".to_string(), None),
                }
            }
            "behavior" => {
                if let Some(b) = BehaviorModeId::from_str_name(&rest) {
                    self.set_behavior(b);
                    self.finish_cmd(true, format!("Поведение: {rest}."), None)
                } else {
                    self.finish_cmd(false, "Доступны: follow, auto, stare, reading, scan, manual.".to_string(), None)
                }
            }
            "look" => {
                if parts.len() >= 3 {
                    if let (Ok(y), Ok(p)) = (parts[1].parse::<f32>(), parts[2].parse::<f32>()) {
                        self.look_at(y, p, 2.6, false);
                        return self.finish_cmd(true, format!("Взгляд: yaw={y:.2}, pitch={p:.2}."), None);
                    }
                }
                match rest.to_ascii_lowercase().as_str() {
                    "left" | "влево" => { self.look_at(-0.62, 0.0, 2.6, false); self.finish_cmd(true, "Смотрит влево.".to_string(), None) }
                    "right" | "вправо" => { self.look_at(0.62, 0.0, 2.6, false); self.finish_cmd(true, "Смотрит вправо.".to_string(), None) }
                    "up" | "вверх" => { self.look_at(0.0, -0.38, 2.6, false); self.finish_cmd(true, "Смотрит вверх.".to_string(), None) }
                    "down" | "вниз" => { self.look_at(0.0, 0.38, 2.6, false); self.finish_cmd(true, "Смотрит вниз.".to_string(), None) }
                    "center" | "centre" | "центр" => { self.look_at(0.0, 0.0, 2.6, false); self.finish_cmd(true, "Смотрит прямо.".to_string(), None) }
                    _ => self.finish_cmd(false, "Укажите: left, right, up, down, center или yaw pitch.".to_string(), None),
                }
            }
            "blink" => {
                let dbl = rest.contains("double") || rest.contains('2');
                self.blink(1.0, 1.0, dbl);
                self.finish_cmd(true, if dbl { "Двойное моргание." } else { "Моргнул." }.to_string(), None)
            }
            "tear" | "cry" => {
                self.trigger_tear();
                self.finish_cmd(true, "Появилась слеза.".to_string(), None)
            }
            "startle" => {
                self.startle(0.95);
                self.finish_cmd(true, "Вздрогнул.".to_string(), None)
            }
            "poke" => {
                self.poke();
                self.finish_cmd(true, "Отшатнулся от касания.".to_string(), None)
            }
            "preset" => {
                if self.apply_preset(&rest) {
                    self.finish_cmd(true, format!("Применён пресет «{rest}»."), None)
                } else {
                    self.finish_cmd(false, format!("Пресет «{rest}» не найден."), None)
                }
            }
            "seed" => {
                if let Some(s) = parts.get(1).and_then(|v| v.parse::<u32>().ok()) {
                    self.reseed(s);
                    self.finish_cmd(true, format!("Seed установлен: {s}."), None)
                } else {
                    self.finish_cmd(false, "Укажите целое число >= 0.".to_string(), None)
                }
            }
            "pause" => { self.paused = true; self.finish_cmd(true, "Пауза.".to_string(), Some("pause")) }
            "resume" | "play" => { self.paused = false; self.finish_cmd(true, "Возобновлено.".to_string(), Some("resume")) }
            "reboot" => { self.reboot(); self.finish_cmd(true, "Перезапуск пробуждения.".to_string(), None) }
            "reset" => { self.reset(); self.finish_cmd(true, "Все настройки сброшены.".to_string(), None) }
            "snapshot" | "png" => self.finish_cmd(true, "Экспорт PNG…".to_string(), Some("snapshot")),
            "ansi" => self.finish_cmd(true, "Экспорт ANSI…".to_string(), Some("ansi")),
            "text" | "txt" => self.finish_cmd(true, "Экспорт текста…".to_string(), Some("text")),
            "api" => self.finish_cmd(true, "Открываю документацию API.".to_string(), Some("api")),
            "hello" | "hi" | "привет" => {
                self.look_at(0.0, 0.0, 2.6, false);
                self.pulse_emotion(EmotionId::Love, 0.55, 2.2);
                self.finish_cmd(true, "Взгляд мягко встретился с вашим.".to_string(), None)
            }
            _ => {
                // Shorthand: allow bare emotion or anatomy name
                if let Some(a) = AnatomyId::from_str_name(input) {
                    self.set_anatomy(a, true);
                    return self.finish_cmd(true, format!("Профиль: {}.", a.as_str()), None);
                }
                if let Some(em) = EmotionId::from_str_name(input) {
                    self.set_emotion(em, None);
                    return self.finish_cmd(true, format!("Эмоция: {}.", em.as_str()), None);
                }
                self.finish_cmd(false, format!("Неизвестная команда «{input}». Введите help."), None)
            }
        }
    }

    fn finish_cmd(
        &mut self,
        ok: bool,
        message: String,
        action: Option<&'static str>,
    ) -> CommandResult {
        self.last_cmd_msg = message.clone();
        CommandResult {
            ok,
            message,
            action,
        }
    }
}
