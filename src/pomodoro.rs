use std::time::{Duration, SystemTime};

use crate::config::Pomodoro as Cfg;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Phase::Focus => "专注",
            Phase::ShortBreak => "短休息",
            Phase::LongBreak => "长休息",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Phase::Focus => "focus",
            Phase::ShortBreak => "short",
            Phase::LongBreak => "long",
        }
    }

    pub fn from_id(s: &str) -> Phase {
        match s {
            "short" => Phase::ShortBreak,
            "long" => Phase::LongBreak,
            _ => Phase::Focus,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Idle,
    Running,
    Paused,
    Alerting,
}

pub struct Pomodoro {
    pub state: State,
    pub phase: Phase,
    /// 本轮已完成的专注个数，做满 long_every 个进入长休息
    pub done_focus: u32,
    /// 到点时刻（墙钟，睡觉也能跟真实时间对上）
    end_at: Option<SystemTime>,
    paused_left: Duration,
    /// 当前这段的总时长
    total: Duration,
    /// 刚结束的那一段是哪种
    pub ended: Option<Phase>,
    pub alert_at: Option<SystemTime>,
    /// “稍后”定下的再次提醒时刻与对应的已结束阶段
    snooze_until: Option<SystemTime>,
    snooze_phase: Option<Phase>,
}

impl Pomodoro {
    pub fn new(cfg: &Cfg) -> Self {
        Self {
            state: State::Idle,
            phase: Phase::Focus,
            done_focus: 0,
            end_at: None,
            paused_left: Duration::ZERO,
            total: Duration::from_secs(cfg.focus_min as u64 * 60),
            ended: None,
            alert_at: None,
            snooze_until: None,
            snooze_phase: None,
        }
    }

    /// “稍后”还剩多久
    pub fn snooze_left(&self) -> Option<Duration> {
        self.snooze_until
            .map(|t| t.duration_since(SystemTime::now()).unwrap_or(Duration::ZERO))
    }

    pub fn total(&self) -> Duration {
        self.total
    }

    fn phase_total(cfg: &Cfg, phase: Phase) -> Duration {
        let m = match phase {
            Phase::Focus => cfg.focus_min,
            Phase::ShortBreak => cfg.short_break_min,
            Phase::LongBreak => cfg.long_break_min,
        };
        Duration::from_secs(m.max(1) as u64 * 60)
    }

    /// 按住当前段开始计时
    pub fn start(&mut self, cfg: &Cfg) {
        self.total = Self::phase_total(cfg, self.phase);
        self.paused_left = self.total;
        self.end_at = Some(SystemTime::now() + self.total);
        self.state = State::Running;
        self.ended = None;
        self.alert_at = None;
        self.snooze_until = None;
        self.snooze_phase = None;
    }

    pub fn pause(&mut self) {
        if self.state == State::Running {
            self.paused_left = self.remaining();
            self.end_at = None;
            self.state = State::Paused;
        }
    }

    pub fn resume(&mut self) {
        if self.state == State::Paused {
            self.end_at = Some(SystemTime::now() + self.paused_left);
            self.state = State::Running;
        }
    }

    pub fn remaining(&self) -> Duration {
        match self.state {
            State::Running => match self.end_at {
                Some(t) => t
                    .duration_since(SystemTime::now())
                    .unwrap_or(Duration::ZERO),
                None => Duration::ZERO,
            },
            State::Paused => self.paused_left,
            State::Alerting => Duration::ZERO,
            State::Idle => self.total,
        }
    }

    pub fn progress(&self) -> f32 {
        let total = self.total.as_secs_f32().max(0.001);
        1.0 - (self.remaining().as_secs_f32() / total).clamp(0.0, 1.0)
    }

    /// 每帧调用。某一段刚走完时返回那一段。
    pub fn tick(&mut self) -> Option<Phase> {
        // 待机中且“稍后”到期：重新弹提醒
        if self.state == State::Idle {
            if let (Some(at), Some(ph)) = (self.snooze_until, self.snooze_phase) {
                if SystemTime::now() >= at {
                    self.snooze_until = None;
                    self.snooze_phase = None;
                    self.ended = Some(ph);
                    self.state = State::Alerting;
                    self.alert_at = Some(SystemTime::now());
                    return Some(ph);
                }
            }
            return None;
        }
        if self.state != State::Running {
            return None;
        }
        if self.remaining() > Duration::ZERO {
            return None;
        }
        let ended = self.phase;
        self.ended = Some(ended);
        self.state = State::Alerting;
        self.alert_at = Some(SystemTime::now());

        if ended == Phase::Focus {
            self.done_focus += 1;
        }
        Some(ended)
    }

    /// 提醒态下该进入的下一段
    pub fn next_phase(&self, cfg: &Cfg) -> Phase {
        match self.ended {
            Some(Phase::Focus) => {
                let every = cfg.long_every.max(1);
                if self.done_focus % every == 0 {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            _ => Phase::Focus,
        }
    }

    /// 提醒态：开始下一段
    pub fn accept_next(&mut self, cfg: &Cfg) {
        let next = self.next_phase(cfg);
        if self.ended == Some(Phase::LongBreak) {
            self.done_focus = 0;
        }
        self.phase = next;
        self.state = State::Idle;
        self.snooze_until = None;
        self.snooze_phase = None;
        self.total = Self::phase_total(cfg, next);
        self.paused_left = self.total;
        self.end_at = None;
        self.alert_at = None;
        self.ended = None;
    }

    /// 稍后几分钟再提醒：先按下一段待机，到点重新弹同一个提醒
    pub fn snooze(&mut self, cfg: &Cfg, minutes: u32) {
        let ended = self.ended.or(Some(self.phase));
        self.dismiss(cfg);
        self.snooze_phase = ended;
        self.snooze_until =
            Some(SystemTime::now() + Duration::from_secs(minutes.max(1) as u64 * 60));
    }

    /// 提醒态：先不开始，回到待机
    pub fn dismiss(&mut self, cfg: &Cfg) {
        if self.ended == Some(Phase::LongBreak) {
            self.done_focus = 0;
        }
        self.phase = self.next_phase(cfg);
        self.state = State::Idle;
        self.total = Self::phase_total(cfg, self.phase);
        self.paused_left = self.total;
        self.end_at = None;
        self.alert_at = None;
        self.ended = None;
    }

    /// 提醒态：一直闪烁的秒数；超过就停帧省电
    pub fn flashing(&self, flash_secs: f32) -> bool {
        match (self.state, self.alert_at) {
            (State::Alerting, Some(t)) => {
                SystemTime::now()
                    .duration_since(t)
                    .map(|d| d.as_secs_f32() < flash_secs)
                    .unwrap_or(false)
            }
            _ => false,
        }
    }

    pub fn alert_elapsed(&self) -> f32 {
        match self.alert_at {
            Some(t) => SystemTime::now()
                .duration_since(t)
                .map(|d| d.as_secs_f32())
                .unwrap_or(0.0),
            None => 0.0,
        }
    }

    /// 存一份快照；只有正在跑或暂停时才有意义
    pub fn snapshot(&self) -> Option<(Phase, u32, u64)> {
        match self.state {
            State::Running | State::Paused => {
                Some((self.phase, self.done_focus, self.remaining().as_secs()))
            }
            _ => None,
        }
    }

    /// 从快照恢复：以“已暂停”的状态接上，不自己偷偷开始
    pub fn restore(&mut self, cfg: &Cfg, phase: Phase, done_focus: u32, remaining_secs: u64) {
        self.phase = phase;
        self.done_focus = done_focus;
        self.total = Self::phase_total(cfg, phase);
        let left = remaining_secs.min(self.total.as_secs());
        self.paused_left = Duration::from_secs(left);
        self.end_at = None;
        self.state = State::Paused;
        self.ended = None;
        self.alert_at = None;
    }

    /// 待机时跟着设置里的时长变化
    pub fn refresh_idle(&mut self, cfg: &Cfg) {
        if self.state == State::Idle {
            self.total = Self::phase_total(cfg, self.phase);
            self.paused_left = self.total;
        }
    }

    pub fn reset(&mut self, cfg: &Cfg) {
        self.done_focus = 0;
        self.phase = Phase::Focus;
        self.state = State::Idle;
        self.snooze_until = None;
        self.snooze_phase = None;
        self.total = Self::phase_total(cfg, Phase::Focus);
        self.paused_left = self.total;
        self.end_at = None;
        self.alert_at = None;
        self.ended = None;
    }
}

pub fn mmss(d: Duration) -> String {
    let s = d.as_secs();
    format!("{:02}:{:02}", s / 60, s % 60)
}
