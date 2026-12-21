//! When the screen and the vault lock. Time is an input (seconds on the wall clock, so time spent asleep counts),
//! which keeps every rule testable without waiting.

use crate::error::VaultError;

/// Seconds on the wall clock.
pub type Seconds = u64;

const MINUTE: Seconds = 60;
const HOUR: Seconds = 60 * MINUTE;

/// How long the computer may stay unattended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockSettings {
    idle: Seconds,
    vault: Seconds,
}

impl LockSettings {
    /// 15 minutes idle, 2 hours until the vault locks.
    pub const DEFAULT: Self = Self {
        idle: 15 * MINUTE,
        vault: 2 * HOUR,
    };

    /// Sets the idle time (5 to 60 minutes) and the vault time (2 to 24 hours). Other values, zero included,
    /// are refused: the lock cannot be switched off.
    pub fn new(idle_minutes: u64, vault_hours: u64) -> Result<Self, VaultError> {
        if !(5..=60).contains(&idle_minutes) {
            return Err(VaultError::IdleTimeOutOfRange);
        }
        if !(2..=24).contains(&vault_hours) {
            return Err(VaultError::VaultTimeOutOfRange);
        }
        Ok(Self {
            idle: idle_minutes * MINUTE,
            vault: vault_hours * HOUR,
        })
    }
}

impl Default for LockSettings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The sessions, as far as the lock cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sessions {
    /// Sessions that are working now.
    pub running: u32,
    /// Sessions that only wait for the user.
    pub waiting: u32,
}

/// Where the computer gets its power.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Power {
    /// Plugged in.
    Mains,
    /// Running on the battery.
    Battery,
}

/// How closed the app is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// In use.
    Open,
    /// The screen is locked, since this time. The vault is still open.
    ScreenLocked { since: Seconds },
    /// The vault is locked too: only the password or the recovery key opens it.
    VaultLocked,
}

/// What a call changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockEvent {
    /// The screen locked.
    ScreenLocked,
    /// The vault locked: the caller drops the open vault.
    VaultLocked,
    /// The running sessions paused because the vault locked.
    SessionsPaused,
}

/// The lock rules of one app.
#[derive(Debug)]
pub struct Guard {
    settings: LockSettings,
    phase: Phase,
    last_input: Seconds,
    sessions: Sessions,
    paused: bool,
}

impl Guard {
    /// Starts open, with the user just there.
    pub fn new(settings: LockSettings, now: Seconds) -> Self {
        Self {
            settings,
            phase: Phase::Open,
            last_input: now,
            sessions: Sessions::default(),
            paused: false,
        }
    }

    /// The state now.
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// True when the vault locked while sessions were running and they have not been resumed.
    pub fn sessions_paused(&self) -> bool {
        self.paused
    }

    /// The user touched the keyboard or the mouse. It counts only while the screen is open.
    pub fn input(&mut self, now: Seconds) {
        if self.phase == Phase::Open {
            self.last_input = now;
        }
    }

    /// Tells the state of the sessions and applies the rules.
    pub fn set_sessions(&mut self, now: Seconds, sessions: Sessions) -> Vec<LockEvent> {
        self.sessions = sessions;
        self.tick(now)
    }

    /// The computer goes to sleep: the screen locks at once.
    pub fn sleeping(&mut self, now: Seconds) -> Vec<LockEvent> {
        let mut events = Vec::new();
        if self.phase == Phase::Open {
            self.phase = Phase::ScreenLocked { since: now };
            events.push(LockEvent::ScreenLocked);
        }
        events.extend(self.tick(now));
        events
    }

    /// Applies the time rules. Call it now and then, and when the computer wakes up.
    pub fn tick(&mut self, now: Seconds) -> Vec<LockEvent> {
        let mut events = Vec::new();
        if self.phase == Phase::Open && now.saturating_sub(self.last_input) >= self.settings.idle {
            self.phase = Phase::ScreenLocked { since: now };
            events.push(LockEvent::ScreenLocked);
        }
        if let Phase::ScreenLocked { since } = self.phase {
            let nothing_running = self.sessions.running == 0;
            let time_is_over = now.saturating_sub(since) >= self.settings.vault;
            if nothing_running || time_is_over {
                self.phase = Phase::VaultLocked;
                events.push(LockEvent::VaultLocked);
                if self.sessions.running > 0 {
                    self.paused = true;
                    events.push(LockEvent::SessionsPaused);
                }
            }
        }
        events
    }

    /// The user proved who they are. This opens the screen; a locked vault stays locked until it is unlocked.
    pub fn authenticate(&mut self, now: Seconds) -> Result<(), VaultError> {
        match self.phase {
            Phase::VaultLocked => Err(VaultError::VaultLocked),
            Phase::ScreenLocked { .. } | Phase::Open => {
                self.phase = Phase::Open;
                self.last_input = now;
                Ok(())
            }
        }
    }

    /// The vault was unlocked with the password or the recovery key: the app is open again and the paused
    /// sessions may resume.
    pub fn vault_unlocked(&mut self, now: Seconds) {
        self.phase = Phase::Open;
        self.last_input = now;
        self.paused = false;
    }

    /// Starting a session or changing a setting needs this to pass.
    pub fn allow_change(&self) -> Result<(), VaultError> {
        match self.phase {
            Phase::Open => Ok(()),
            Phase::ScreenLocked { .. } => Err(VaultError::AuthenticationNeeded),
            Phase::VaultLocked => Err(VaultError::VaultLocked),
        }
    }

    /// True when the computer must not go to sleep: a session is running, there is mains power, and the app
    /// is not paused.
    pub fn keep_awake(&self, power: Power) -> bool {
        self.sessions.running > 0 && power == Power::Mains && !self.paused
    }
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
mod tests {
    use super::*;

    const MIN: Seconds = 60;
    const HOUR: Seconds = 3600;

    fn running() -> Sessions {
        Sessions {
            running: 1,
            waiting: 0,
        }
    }

    #[test]
    fn E03_C20_the_screen_locks_after_the_idle_time() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        assert!(guard.tick(14 * MIN + 59).is_empty());
        assert_eq!(guard.phase(), Phase::Open);
        guard.set_sessions(14 * MIN + 59, running());
        let events = guard.tick(15 * MIN);
        assert_eq!(events, vec![LockEvent::ScreenLocked]);
        assert_eq!(guard.phase(), Phase::ScreenLocked { since: 15 * MIN });
    }

    #[test]
    fn E03_C20_input_moves_the_idle_time_forward() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        guard.input(10 * MIN);
        assert!(guard.tick(20 * MIN).is_empty());
        assert_eq!(
            guard.tick(25 * MIN),
            vec![LockEvent::ScreenLocked, LockEvent::VaultLocked]
        );
    }

    #[test]
    fn E03_C20_the_screen_locks_when_the_computer_goes_to_sleep() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        guard.set_sessions(MIN, running());
        let events = guard.sleeping(2 * MIN);
        assert_eq!(events, vec![LockEvent::ScreenLocked]);
        assert_eq!(guard.phase(), Phase::ScreenLocked { since: 2 * MIN });
    }

    #[test]
    fn E03_C21_without_a_running_session_the_vault_locks_with_the_screen() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        let events = guard.tick(15 * MIN);
        assert_eq!(
            events,
            vec![LockEvent::ScreenLocked, LockEvent::VaultLocked]
        );
        assert_eq!(guard.phase(), Phase::VaultLocked);
        assert!(!guard.sessions_paused());
    }

    #[test]
    fn E03_C22_with_a_running_session_the_vault_locks_after_the_vault_time_and_the_session_pauses()
    {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        guard.set_sessions(0, running());
        guard.tick(15 * MIN);
        assert!(guard.tick(15 * MIN + 2 * HOUR - 1).is_empty());
        let events = guard.tick(15 * MIN + 2 * HOUR);
        assert_eq!(
            events,
            vec![LockEvent::VaultLocked, LockEvent::SessionsPaused]
        );
        assert!(guard.sessions_paused());
    }

    #[test]
    fn E03_C22_time_spent_asleep_counts() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        guard.set_sessions(0, running());
        guard.sleeping(5 * MIN);
        // the computer wakes up three hours later; no tick ran in between
        let events = guard.tick(5 * MIN + 3 * HOUR);
        assert_eq!(
            events,
            vec![LockEvent::VaultLocked, LockEvent::SessionsPaused]
        );
    }

    #[test]
    fn E03_C22_unlocking_the_vault_lets_the_sessions_resume() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        guard.set_sessions(0, running());
        guard.sleeping(MIN);
        guard.tick(MIN + 2 * HOUR);
        assert!(guard.sessions_paused());
        guard.vault_unlocked(MIN + 2 * HOUR + 5);
        assert!(!guard.sessions_paused());
        assert_eq!(guard.phase(), Phase::Open);
    }

    #[test]
    fn E03_C23_while_only_the_screen_is_locked_a_change_needs_authentication() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        guard.set_sessions(0, running());
        guard.tick(15 * MIN);
        assert!(matches!(
            guard.allow_change(),
            Err(VaultError::AuthenticationNeeded)
        ));
        guard.authenticate(16 * MIN).unwrap();
        assert!(guard.allow_change().is_ok());
    }

    #[test]
    fn E03_C23_authentication_does_not_open_a_locked_vault() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        guard.tick(15 * MIN);
        assert!(matches!(
            guard.authenticate(16 * MIN),
            Err(VaultError::VaultLocked)
        ));
        assert!(matches!(guard.allow_change(), Err(VaultError::VaultLocked)));
    }

    #[test]
    fn E03_C32_the_idle_time_is_15_minutes_by_default() {
        assert_eq!(LockSettings::default(), LockSettings::DEFAULT);
        assert_eq!(LockSettings::DEFAULT.idle, 15 * MIN);
    }

    #[test]
    fn E03_C32_the_idle_time_can_be_set_from_5_to_60_minutes_and_not_switched_off() {
        assert!(LockSettings::new(5, 2).is_ok());
        assert!(LockSettings::new(60, 2).is_ok());
        for bad in [0, 1, 4, 61, 600] {
            assert!(matches!(
                LockSettings::new(bad, 2),
                Err(VaultError::IdleTimeOutOfRange)
            ));
        }
        let custom = LockSettings::new(5, 2).unwrap();
        let mut guard = Guard::new(custom, 0);
        assert_eq!(
            guard.tick(5 * MIN),
            vec![LockEvent::ScreenLocked, LockEvent::VaultLocked]
        );
    }

    #[test]
    fn E03_C33_the_vault_time_is_2_hours_by_default_and_can_be_set_from_2_to_24() {
        assert_eq!(LockSettings::DEFAULT.vault, 2 * HOUR);
        assert!(LockSettings::new(15, 2).is_ok());
        assert!(LockSettings::new(15, 24).is_ok());
        for bad in [0, 1, 25, 100] {
            assert!(matches!(
                LockSettings::new(15, bad),
                Err(VaultError::VaultTimeOutOfRange)
            ));
        }
        let long = LockSettings::new(15, 24).unwrap();
        let mut guard = Guard::new(long, 0);
        guard.set_sessions(0, running());
        guard.tick(15 * MIN);
        assert!(guard.tick(15 * MIN + 23 * HOUR).is_empty());
        assert!(!guard.tick(15 * MIN + 24 * HOUR).is_empty());
    }

    #[test]
    fn E03_C34_with_the_screen_locked_the_vault_locks_at_once_when_no_session_runs_any_more() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        guard.set_sessions(0, running());
        guard.tick(15 * MIN);
        let events = guard.set_sessions(
            20 * MIN,
            Sessions {
                running: 0,
                waiting: 0,
            },
        );
        assert_eq!(events, vec![LockEvent::VaultLocked]);
        assert!(!guard.sessions_paused());
    }

    #[test]
    fn E03_C34_with_the_screen_locked_the_vault_locks_at_once_when_all_sessions_only_wait() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        guard.set_sessions(0, running());
        guard.tick(15 * MIN);
        let events = guard.set_sessions(
            20 * MIN,
            Sessions {
                running: 0,
                waiting: 2,
            },
        );
        assert_eq!(events, vec![LockEvent::VaultLocked]);
    }

    #[test]
    fn E03_C35_the_computer_stays_awake_only_for_a_running_session_on_mains_power() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        assert!(!guard.keep_awake(Power::Mains), "no session");
        guard.set_sessions(0, running());
        assert!(guard.keep_awake(Power::Mains));
        assert!(!guard.keep_awake(Power::Battery), "on battery");
        guard.set_sessions(
            1,
            Sessions {
                running: 0,
                waiting: 1,
            },
        );
        assert!(!guard.keep_awake(Power::Mains), "only waiting for the user");
        guard.set_sessions(2, Sessions::default());
        assert!(!guard.keep_awake(Power::Mains), "the session ended");
    }

    #[test]
    fn E03_C35_a_paused_session_does_not_keep_the_computer_awake() {
        let mut guard = Guard::new(LockSettings::DEFAULT, 0);
        guard.set_sessions(0, running());
        guard.sleeping(MIN);
        guard.tick(MIN + 2 * HOUR);
        assert!(guard.sessions_paused());
        assert!(!guard.keep_awake(Power::Mains));
    }
}
