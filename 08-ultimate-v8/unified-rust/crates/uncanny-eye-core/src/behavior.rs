//! Deterministic autonomous gaze, blink scheduling, reading, scanning, and REM behavior.

use crate::math::{clamp, exp_approach, h2, Rng};
use crate::types::{BehaviorModeId, EmotionId, EmotionProfile};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlinkKind {
    Spontaneous,
    Reflex,
    Emotional,
}

#[derive(Clone, Copy, Debug)]
pub struct BlinkTrigger {
    pub kind: BlinkKind,
    pub depth: f32,
    pub slow: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct BehaviorDecision {
    pub target_yaw: f32,
    pub target_pitch: f32,
    pub trigger_blink: Option<BlinkTrigger>,
    pub did_saccade: bool,
}

#[derive(Clone, Debug)]
pub struct BehaviorEngine {
    pub activity: &'static str,
    pub saccade_count: u32,
    target_yaw: f32,
    target_pitch: f32,
    cursor_yaw: f32,
    cursor_pitch: f32,
    cursor_moved_at: f32,
    cursor_seen: bool,
    manual_yaw: f32,
    manual_pitch: f32,
    manual_until: f32,
    manual_pinned: bool,
    typing_until: f32,
    typing_x: f32,
    next_fixation: f32,
    next_spontaneous_blink: f32,
    /// Switches micro-restlessness of autonomous gaze on/off.
    pub micro_restless: bool,
    emotional_blink_at: f32,
    emotional_ready_at: f32,
    read_line: u8,
    read_pos: u8,
    read_steps: u8,
    read_next: f32,
    scan_dir: f32,
    scan_x: f32,
    scan_y: f32,
    scan_next: f32,
    rem_burst_until: f32,
    rem_next_burst: f32,
    rem_next_move: f32,
}

impl Default for BehaviorEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl BehaviorEngine {
    pub fn new() -> Self {
        Self {
            activity: "пробуждается",
            saccade_count: 0,
            target_yaw: 0.04,
            target_pitch: 0.04,
            cursor_yaw: 0.0,
            cursor_pitch: 0.0,
            cursor_moved_at: -20.0,
            cursor_seen: false,
            manual_yaw: 0.0,
            manual_pitch: 0.0,
            manual_until: 0.0,
            manual_pinned: false,
            typing_until: 0.0,
            typing_x: -0.22,
            next_fixation: 1.1,
            next_spontaneous_blink: 2.6,
            micro_restless: true,
            emotional_blink_at: -1.0,
            emotional_ready_at: 0.0,
            read_line: 0,
            read_pos: 0,
            read_steps: 7,
            read_next: 0.0,
            scan_dir: 1.0,
            scan_x: -0.55,
            scan_y: 0.0,
            scan_next: 0.0,
            rem_burst_until: 0.0,
            rem_next_burst: 2.8,
            rem_next_move: 0.0,
        }
    }

    pub fn notice_cursor(
        &mut self,
        time: f32,
        yaw: f32,
        pitch: f32,
        _mode: BehaviorModeId,
        _rng: &mut Rng,
    ) {
        let moved = h2(yaw - self.cursor_yaw, pitch - self.cursor_pitch);
        self.cursor_yaw = clamp(yaw, -0.86, 0.86);
        self.cursor_pitch = clamp(pitch, -0.58, 0.58);
        self.cursor_seen = true;
        if moved > 0.012 {
            self.cursor_moved_at = time;
        }
        // Cursor motion no longer schedules reflex blinks: fast mouse sweeps
        // previously re-armed a blink almost every frame and looked nervous.
    }

    pub fn notice_typing(&mut self, time: f32, char_count: usize, rng: &mut Rng) {
        self.typing_until = time + 1.25;
        self.typing_x = clamp(-0.36 + char_count as f32 * 0.013, -0.36, 0.34);
        if self.emotional_blink_at < 0.0 && time >= self.emotional_ready_at && rng.next_f32() < 0.04
        {
            self.schedule_emotional_blink(time, rng.range(0.06, 0.28));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn look_at(
        &mut self,
        time: f32,
        yaw: f32,
        pitch: f32,
        _cur_yaw: f32,
        _cur_pitch: f32,
        duration: f32,
        label: &'static str,
        pin: bool,
        _rng: &mut Rng,
    ) {
        self.manual_yaw = clamp(yaw, -0.86, 0.86);
        self.manual_pitch = clamp(pitch, -0.58, 0.58);
        self.manual_pinned = pin;
        self.manual_until = if pin { f32::INFINITY } else { time + duration };
        self.activity = label;
        self.saccade_count += 1;
        // Cursor-follow target updates must not arm reflex blinks; continuous
        // cursor movement was re-triggering a blink on almost every stop.
    }

    pub(crate) fn directed(&self) -> bool {
        self.manual_pinned || self.cursor_seen
    }

    pub fn clear_manual(&mut self) {
        self.manual_pinned = false;
        self.manual_until = 0.0;
    }

    fn schedule_emotional_blink(&mut self, time: f32, delay: f32) {
        if self.emotional_blink_at < 0.0 && time >= self.emotional_ready_at {
            self.emotional_blink_at = time + delay;
        }
    }

    pub(crate) fn on_blink(&mut self, time: f32, kind: BlinkKind) {
        if kind != BlinkKind::Spontaneous {
            self.next_spontaneous_blink = self.next_spontaneous_blink.max(time + 1.8);
        }
        self.emotional_ready_at = time + 2.4;
    }

    pub fn on_mode_change(&mut self, time: f32, mode: BehaviorModeId) {
        self.next_fixation = time;
        if mode != BehaviorModeId::Manual {
            self.manual_pinned = false;
        }
        match mode {
            BehaviorModeId::Reading => {
                self.read_line = 0;
                self.read_pos = 0;
                self.read_steps = 7;
                self.read_next = time + 0.2;
                self.activity = "читает невидимые строки";
            }
            BehaviorModeId::Scan => {
                self.scan_dir = 1.0;
                self.scan_x = -0.58;
                self.scan_y = -0.04;
                self.scan_next = time + 0.15;
                self.activity = "сканирует пространство";
            }
            BehaviorModeId::Stare => self.activity = "не сводит с вас взгляда",
            BehaviorModeId::Auto => self.activity = "наблюдает самостоятельно",
            BehaviorModeId::Manual => {
                self.manual_pinned = true;
                self.activity = "удерживает направление";
            }
            BehaviorModeId::Follow => {
                self.activity = if self.cursor_seen {
                    "следит за курсором"
                } else {
                    "спокойно наблюдает"
                };
            }
        }
    }

    pub fn on_emotion_change(
        &mut self,
        time: f32,
        emotion: EmotionId,
        cur_yaw: f32,
        cur_pitch: f32,
        rng: &mut Rng,
    ) {
        self.emotional_blink_at = -1.0;
        self.rem_burst_until = 0.0;
        if !self.manual_pinned {
            self.manual_until = 0.0;
            self.target_yaw = cur_yaw;
            self.target_pitch = cur_pitch;
            self.next_fixation = time + 0.65;
        }
        match emotion {
            EmotionId::Dream => {
                self.rem_next_burst = time + rng.range(2.2, 4.8);
                self.activity = "мечтает";
            }
            EmotionId::Shock => {
                let (ty, tp) = if self.cursor_seen {
                    (self.cursor_yaw, self.cursor_pitch)
                } else {
                    (cur_yaw, cur_pitch)
                };
                self.look_at(
                    time,
                    ty,
                    tp,
                    cur_yaw,
                    cur_pitch,
                    1.5,
                    "замер в шоке",
                    false,
                    rng,
                );
            }
            EmotionId::Rage | EmotionId::Hunt => {
                let ty = if self.cursor_seen {
                    self.cursor_yaw * 0.7
                } else {
                    0.0
                };
                let label = if emotion == EmotionId::Hunt {
                    "взял цель на прицел"
                } else {
                    "сверлит напряжённым взглядом"
                };
                self.look_at(time, ty, -0.02, cur_yaw, cur_pitch, 2.2, label, false, rng);
            }
            EmotionId::Disgust => {
                let away =
                    (if self.cursor_yaw >= 0.0 { -1.0 } else { 1.0 }) * rng.range(0.32, 0.54);
                self.look_at(
                    time,
                    away,
                    -0.06,
                    cur_yaw,
                    cur_pitch,
                    1.6,
                    "отворачивается",
                    false,
                    rng,
                );
                self.schedule_emotional_blink(time, 0.26);
            }
            EmotionId::Love => {
                let ty = if self.cursor_seen {
                    self.cursor_yaw * 0.35
                } else {
                    0.0
                };
                self.look_at(
                    time,
                    ty,
                    0.0,
                    cur_yaw,
                    cur_pitch,
                    2.6,
                    "мягко удерживает взгляд",
                    false,
                    rng,
                );
                self.schedule_emotional_blink(time, rng.range(0.7, 1.2));
            }
            EmotionId::StronglyInLove => {
                let ty = if self.cursor_seen {
                    self.cursor_yaw * 0.45
                } else {
                    0.0
                };
                self.look_at(
                    time,
                    ty,
                    -0.01,
                    cur_yaw,
                    cur_pitch,
                    3.0,
                    "влюблённо смотрит на вас",
                    false,
                    rng,
                );
                self.schedule_emotional_blink(time, rng.range(0.6, 1.1));
            }
            EmotionId::Sadness => {
                let ty = rng.gauss() * 0.14;
                self.look_at(
                    time,
                    ty,
                    0.24,
                    cur_yaw,
                    cur_pitch,
                    3.2,
                    "тихо опустил взгляд",
                    false,
                    rng,
                );
            }
            EmotionId::Fear => {
                self.next_fixation = time + 0.14;
                self.activity = "тревожно озирается";
            }
            EmotionId::Focus => {
                self.look_at(
                    time,
                    0.0,
                    0.0,
                    cur_yaw,
                    cur_pitch,
                    2.2,
                    "собранно фокусируется",
                    false,
                    rng,
                );
            }
            EmotionId::Sleepy => self.activity = "тяжело дремлет",
            EmotionId::Neutral => self.activity = "спокойно наблюдает",
            EmotionId::Curiosity => {
                let ty = if self.cursor_seen {
                    self.cursor_yaw
                } else {
                    (cur_yaw + 0.22).clamp(-0.45, 0.45)
                };
                self.look_at(
                    time,
                    ty,
                    0.02,
                    cur_yaw,
                    cur_pitch,
                    1.7,
                    "изучает движение",
                    false,
                    rng,
                );
            }
            EmotionId::Suspicion => {
                let ty = if self.cursor_seen {
                    self.cursor_yaw * 0.82
                } else {
                    -0.12
                };
                self.look_at(
                    time,
                    ty,
                    -0.04,
                    cur_yaw,
                    cur_pitch,
                    2.0,
                    "наблюдает с подозрением",
                    false,
                    rng,
                );
            }
            EmotionId::Awe => {
                self.look_at(
                    time,
                    0.0,
                    -0.10,
                    cur_yaw,
                    cur_pitch,
                    3.4,
                    "смотрит с восторгом",
                    false,
                    rng,
                );
            }
        }
    }

    pub fn is_in_rem_burst(&self, time: f32) -> bool {
        time < self.rem_burst_until
    }

    fn schedule_next_spontaneous_blink(
        &mut self,
        time: f32,
        profile: &EmotionProfile,
        blink_rate: f32,
        organicity: f32,
        rng: &mut Rng,
    ) {
        let [a, b] = profile.blink_interval;
        let rate = blink_rate.max(0.08);
        let skew = 1.15 + organicity * 0.8;
        let span = (a + (b - a) * rng.next_f32().powf(skew)) / rate;
        self.next_spontaneous_blink = time + clamp(span, 0.45, 42.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn pick_autonomous_fixation(
        &mut self,
        time: f32,
        cur_yaw: f32,
        cur_pitch: f32,
        emotion: EmotionId,
        profile: &EmotionProfile,
        organicity: f32,
        rng: &mut Rng,
    ) {
        self.saccade_count += 1;
        let roll = rng.next_f32();
        let bias_y = profile.gaze_bias_y;

        if emotion == EmotionId::Fear {
            let side = if rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
            self.target_yaw = side * rng.range(0.28, 0.66);
            self.target_pitch = rng.gauss() * 0.24 + bias_y;
            self.activity = "тревожно озирается";
        } else if emotion == EmotionId::Sleepy && roll < 0.62 {
            self.target_yaw = rng.gauss() * 0.18;
            self.target_pitch = rng.range(0.08, 0.32) + bias_y;
            self.activity = "тяжело дремлет";
        } else if emotion == EmotionId::Sadness && roll < 0.72 {
            self.target_yaw = rng.gauss() * 0.22;
            self.target_pitch = rng.range(0.18, 0.36);
            self.activity = "опустил взгляд";
        } else if roll < 0.34 || matches!(emotion, EmotionId::StronglyInLove) && roll < 0.68 {
            self.target_yaw = rng.gauss() * (0.06 + organicity * 0.05);
            self.target_pitch = rng.gauss() * (0.04 + organicity * 0.04) + bias_y * 0.5;
            self.activity = match emotion {
                EmotionId::Love => "тепло смотрит на вас",
                EmotionId::StronglyInLove => "сияет и любуется вами",
                _ => "изучает вас",
            };
        } else if roll < 0.56 && self.cursor_seen {
            self.target_yaw = self.cursor_yaw;
            self.target_pitch = self.cursor_pitch;
            self.activity = "проверяет курсор";
        } else if roll < 0.78 {
            let side = if rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
            self.target_yaw = side * rng.range(0.38, 0.66);
            self.target_pitch = rng.gauss() * 0.20 + bias_y;
            self.activity = "уловил движение в стороне";
        } else {
            self.target_yaw = rng.gauss() * 0.48;
            self.target_pitch = rng.gauss() * 0.26 + bias_y;
            self.activity = "вглядывается вдаль";
        }

        self.target_yaw = clamp(self.target_yaw, -0.84, 0.84);
        self.target_pitch = clamp(self.target_pitch, -0.56, 0.56);

        let long_pause = rng.next_f32() < 0.14 + (1.0 - organicity) * 0.08;
        let base_delay = if long_pause {
            rng.range(2.5, 5.4)
        } else {
            rng.range(0.42, 2.3)
        };
        let restless_scale = if self.micro_restless { 1.0 } else { 0.55 };
        let restlessness =
            (profile.restlessness * restless_scale * (0.45 + organicity * 0.8)).max(0.18);
        let distance = h2(self.target_yaw - cur_yaw, self.target_pitch - cur_pitch);
        self.next_fixation = time + base_delay / restlessness + distance * 0.18;

        if h2(self.target_yaw - cur_yaw, self.target_pitch - cur_pitch) > 0.46
            && rng.next_f32() < 0.34 * organicity
        {
            self.schedule_emotional_blink(time, rng.range(0.08, 0.24));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        time: f32,
        dt: f32,
        cur_yaw: f32,
        cur_pitch: f32,
        mode: BehaviorModeId,
        autonomous: bool,
        emotion: EmotionId,
        profile: &EmotionProfile,
        blink_rate: f32,
        organicity: f32,
        is_frozen: bool,
        blink_idle: bool,
        sleep_factor: f32,
        rng: &mut Rng,
    ) -> BehaviorDecision {
        let mut did_saccade = false;

        if !is_frozen {
            if emotion == EmotionId::Dream || sleep_factor > 0.75 {
                if time > self.rem_next_burst {
                    self.rem_burst_until = time + rng.range(1.4, 3.6);
                    self.rem_next_burst = self.rem_burst_until + rng.range(2.2, 6.2);
                    self.rem_next_move = time;
                    self.activity = "Мечтательный взгляд";
                }
                if time < self.rem_burst_until {
                    if time >= self.rem_next_move {
                        self.target_yaw = -0.12 + rng.gauss() * 0.09;
                        self.target_pitch = -0.16 + rng.gauss() * 0.045;
                        self.rem_next_move = time + rng.range(0.75, 1.45);
                        self.saccade_count += 1;
                        did_saccade = true;
                    }
                } else {
                    self.target_yaw = exp_approach(self.target_yaw, 0.04, dt, 2.2);
                    self.target_pitch = exp_approach(self.target_pitch, -0.16, dt, 2.2);
                    if self.activity == "Мечтательный взгляд" {
                        self.activity = "мечтает";
                    }
                }
            } else if self.manual_pinned
                || time < self.manual_until
                || mode == BehaviorModeId::Manual
            {
                self.target_yaw = self.manual_yaw;
                self.target_pitch = self.manual_pitch;
            } else if time < self.typing_until {
                self.target_yaw = self.typing_x;
                self.target_pitch = 0.40;
                self.activity = "читает ваш ввод";
            } else if !autonomous {
                self.target_yaw = if mode == BehaviorModeId::Follow && self.cursor_seen {
                    self.cursor_yaw
                } else {
                    0.0
                };
                self.target_pitch = if mode == BehaviorModeId::Follow && self.cursor_seen {
                    self.cursor_pitch
                } else {
                    profile.gaze_bias_y
                };
                self.activity = if mode == BehaviorModeId::Follow && self.cursor_seen {
                    "следит за курсором"
                } else {
                    "автономность на паузе"
                };
            } else if mode == BehaviorModeId::Reading {
                if time >= self.read_next {
                    self.saccade_count += 1;
                    self.read_pos += 1;
                    if rng.next_f32() < 0.11 && self.read_pos > 2 {
                        self.read_pos -= 2;
                    }
                    if self.read_pos >= self.read_steps {
                        self.read_pos = 0;
                        self.read_line = (self.read_line + 1) % 6;
                        self.read_steps = rng.range(6.0, 10.0).round() as u8;
                        if rng.next_f32() < 0.65 {
                            self.schedule_emotional_blink(time, 0.04);
                        }
                        self.read_next = time + rng.range(0.28, 0.52);
                    } else {
                        let extra = if rng.next_f32() < 0.16 {
                            rng.range(0.28, 0.72)
                        } else {
                            0.0
                        };
                        self.read_next = time + rng.range(0.15, 0.38) + extra;
                    }
                    self.target_yaw = -0.52
                        + (self.read_pos as f32 / (self.read_steps.max(2) - 1) as f32) * 1.04
                        + rng.gauss() * 0.02;
                    self.target_pitch = -0.02 + self.read_line as f32 * 0.064;
                    self.activity = "читает невидимые строки";
                    did_saccade = true;
                }
            } else if mode == BehaviorModeId::Scan {
                if time >= self.scan_next {
                    self.saccade_count += 1;
                    self.scan_x += self.scan_dir * rng.range(0.22, 0.34);
                    if self.scan_x > 0.64 {
                        self.scan_x = 0.64;
                        self.scan_dir = -1.0;
                        self.scan_y = rng.range(-0.20, 0.22);
                        self.scan_next = time + rng.range(0.35, 0.65);
                    } else if self.scan_x < -0.64 {
                        self.scan_x = -0.64;
                        self.scan_dir = 1.0;
                        self.scan_y = rng.range(-0.20, 0.22);
                        self.scan_next = time + rng.range(0.35, 0.65);
                    } else {
                        self.scan_next = time + rng.range(0.18, 0.36);
                    }
                    self.target_yaw = self.scan_x;
                    self.target_pitch = self.scan_y + rng.gauss() * 0.03;
                    self.activity = "сканирует сектор";
                    did_saccade = true;
                }
            } else if mode == BehaviorModeId::Stare {
                if time >= self.next_fixation {
                    self.target_yaw = rng.gauss() * (0.04 + organicity * 0.04);
                    self.target_pitch =
                        rng.gauss() * (0.03 + organicity * 0.03) + profile.gaze_bias_y * 0.4;
                    self.next_fixation = time + rng.range(0.7, 2.8);
                    self.activity = if emotion == EmotionId::Hunt {
                        "не отрывает взгляда от цели"
                    } else {
                        "смотрит прямо на вас"
                    };
                }
            } else if mode == BehaviorModeId::Follow
                && self.cursor_seen
                && time - self.cursor_moved_at < 2.8 + (1.0 - organicity) * 6.0
            {
                self.target_yaw = self.cursor_yaw;
                self.target_pitch = self.cursor_pitch;
                self.activity = match emotion {
                    EmotionId::Love => "нежно провожает курсор",
                    EmotionId::StronglyInLove => "очарованно следит за вами",
                    _ => "следит за курсором",
                };
                self.next_fixation = time + 0.65;
            } else if time >= self.next_fixation {
                self.pick_autonomous_fixation(
                    time, cur_yaw, cur_pitch, emotion, profile, organicity, rng,
                );
                did_saccade = true;
            }
        }

        let mut trigger_blink = None;
        if self.emotional_blink_at > 0.0
            && time >= self.emotional_blink_at
            && time >= self.emotional_ready_at
            && blink_idle
            && sleep_factor < 0.5
            && !is_frozen
        {
            self.emotional_blink_at = -1.0;
            trigger_blink = Some(BlinkTrigger {
                kind: BlinkKind::Emotional,
                depth: 1.0,
                slow: if matches!(emotion, EmotionId::Love | EmotionId::StronglyInLove) {
                    1.25
                } else {
                    0.92
                },
            });
        } else if autonomous
            && blink_rate > 0.01
            && blink_idle
            && sleep_factor < 0.5
            && !is_frozen
            && time >= self.next_spontaneous_blink
        {
            let partial = rng.next_f32() < 0.16 * organicity;
            trigger_blink = Some(BlinkTrigger {
                kind: BlinkKind::Spontaneous,
                depth: if partial { rng.range(0.55, 0.84) } else { 1.0 },
                slow: rng.range(0.84, 1.24),
            });
            self.schedule_next_spontaneous_blink(time, profile, blink_rate, organicity, rng);
        }

        BehaviorDecision {
            target_yaw: self.target_yaw,
            target_pitch: self.target_pitch,
            trigger_blink,
            did_saccade,
        }
    }
}
