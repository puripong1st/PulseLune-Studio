//! Per-app controls. Headphone state and mutes are global; OBS levels stay in the mix.
use serde::{Deserialize, Serialize};

fn unity() -> f32 { 100.0 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppControls {
    #[serde(default = "unity")]
    pub headphone_pct: f32,
    #[serde(default)]
    pub headphone_muted: bool,
    #[serde(default)]
    pub headphone_level_managed: bool,
    #[serde(default)]
    pub headphone_mute_managed: bool,
    #[serde(default)]
    pub obs_muted: bool,
    #[serde(default)]
    pub linked: bool,
}

impl Default for AppControls {
    fn default() -> Self {
        Self { headphone_pct: 100.0, headphone_muted: false, headphone_level_managed: false, headphone_mute_managed: false, obs_muted: false, linked: false }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum MixChange {
    ObsLevel(f32),
    HeadphoneLevel(f32),
    ObsMuted(bool),
    HeadphoneMuted(bool),
    Link(bool),
    Reset,
}

impl AppControls {
    /// Mutate a proposal only. Caller commits persistence/native operations.
    pub fn change(&mut self, obs_pct: &mut f32, change: &MixChange) -> Result<bool, String> {
        let mut native = false;
        let valid = |value: f32, maximum: f32| value.is_finite() && (0.0..=maximum).contains(&value);
        match *change {
            MixChange::ObsLevel(value) => {
                if !valid(value, if self.linked { 100.0 } else { 200.0 }) { return Err("OBS level is outside the supported range; linked levels support 0–100%".into()); }
                *obs_pct = value;
                if self.linked { self.headphone_pct = value; self.headphone_level_managed = true; native = true; }
            }
            MixChange::HeadphoneLevel(value) => {
                if !valid(value, 100.0) { return Err("Windows headphone level supports 0–100%".into()); }
                self.headphone_pct = value;
                self.headphone_level_managed = true;
                if self.linked { *obs_pct = value; }
                native = true;
            }
            MixChange::ObsMuted(muted) => self.obs_muted = muted,
            MixChange::HeadphoneMuted(muted) => { self.headphone_muted = muted; self.headphone_mute_managed = true; native = true; }
            MixChange::Link(linked) => {
                if linked && *obs_pct > 100.0 { return Err("Reduce OBS to 100% before linking headphone levels".into()); }
                // Linking alone changes no Windows volume or mute state.
                self.linked = linked;
            }
            MixChange::Reset => { self.headphone_pct = 100.0; self.headphone_level_managed = true; *obs_pct = 100.0; native = true; }
        }
        Ok(native)
    }

    #[cfg(test)]
    pub fn headphone_gain(&self) -> f32 {
        if self.headphone_muted { 0.0 } else { self.headphone_pct / 100.0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelApp {
    pub obs_pct: f32,
    pub control: AppControls,
    pub route: Option<crate::config::AppRoute>,
}

#[derive(Deserialize)]
pub struct ModelChange {
    pub index: usize,
    #[serde(flatten)]
    pub change: MixChange,
}

#[derive(Deserialize)]
pub struct ModelRequest {
    pub apps: Vec<ModelApp>,
    #[serde(default)]
    pub panic: bool,
    pub change: Option<ModelChange>,
}

#[derive(Serialize)]
pub struct ModelPeak {
    pub headphone: f32,
    pub obs: f32,
}

#[derive(Serialize)]
pub struct ModelResponse {
    pub simulated: bool,
    pub apps: Vec<ModelApp>,
    pub peaks: Vec<ModelPeak>,
}

/// An isolated-source model, not a Windows capture capability. Runs only when
/// requested, never saves settings, opens devices, or generates audible output.
pub fn simulate(mut request: ModelRequest) -> Result<ModelResponse, String> {
    if request.apps.is_empty() || request.apps.len() > 8 { return Err("Use 1–8 simulated apps".into()); }
    for app in &request.apps {
        if !app.obs_pct.is_finite() || !(0.0..=200.0).contains(&app.obs_pct)
            || !app.control.headphone_pct.is_finite() || !(0.0..=100.0).contains(&app.control.headphone_pct) {
            return Err("Invalid simulated levels".into());
        }
    }
    if let Some(change) = request.change {
        let app = request.apps.get_mut(change.index).ok_or("Unknown simulated app")?;
        app.control.change(&mut app.obs_pct, &change.change)?;
    }
    let mut cfg = crate::config::StudioConfig::default();
    cfg.panic_active = request.panic;
    let peaks = request.apps.iter().enumerate().map(|(i, app)| {
        let key = format!("model-{i}.exe");
        if let Some(route) = app.route { cfg.app_routes.insert(key.clone(), route); }
        cfg.app_volumes_pct.insert(key.clone(), app.obs_pct);
        cfg.app_controls.insert(key.clone(), app.control.clone());
        ModelPeak {
            headphone: if app.control.headphone_muted { 0.0 } else { 0.2 * app.control.headphone_pct / 100.0 },
            obs: 0.2 * cfg.app_obs_gain(&key),
        }
    }).collect();
    Ok(ModelResponse { simulated: true, apps: request.apps, peaks })
}

pub trait VolumeSession {
    fn level(&self) -> Result<f32, String>;
    fn muted(&self) -> Result<bool, String>;
    fn set_level(&self, value: f32) -> Result<(), String>;
    fn set_muted(&self, value: bool) -> Result<(), String>;
}

/// Shared by the Windows adapter and device-failure simulations. Roll back only
/// the fields this command touched; a level command must never unmute a session.
pub fn transact_volume<T: VolumeSession>(targets: &[T], level: Option<f32>, muted: Option<bool>, commit: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    if level.is_some_and(|v| !v.is_finite() || !(0.0..=1.0).contains(&v)) { return Err("Invalid Windows session level".into()); }
    let snapshots: Vec<(f32, bool)> = targets.iter().map(|target| Ok((target.level()?, target.muted()?))).collect::<Result<_, String>>()?;
    let mut touched = 0;
    let result = (|| {
        for target in targets {
            touched += 1;
            if let Some(value) = level { target.set_level(value)?; }
            if let Some(value) = muted { target.set_muted(value)?; }
        }
        commit()
    })();
    if let Err(error) = result {
        let mut failed = false;
        for (target, (previous_level, previous_mute)) in targets[..touched].iter().zip(&snapshots) {
            if level.is_some() { failed |= target.set_level(*previous_level).is_err(); }
            if muted.is_some() { failed |= target.set_muted(*previous_mute).is_err(); }
        }
        return Err(if failed { format!("{error}; Windows volume rollback was incomplete; check app volume in Windows") } else { error });
    }
    Ok(())
}

#[cfg(test)]
mod transaction_tests {
    use super::*;
    use std::cell::Cell;

    struct Fake {
        level: Cell<f32>, muted: Cell<bool>, writes: Cell<usize>, mute_writes: Cell<usize>, fail_on: usize,
    }
    impl Fake {
        fn new(level: f32, muted: bool, fail_on: usize) -> Self {
            Self { level: Cell::new(level), muted: Cell::new(muted), writes: Cell::new(0), mute_writes: Cell::new(0), fail_on }
        }
    }
    impl VolumeSession for Fake {
        fn level(&self) -> Result<f32, String> { Ok(self.level.get()) }
        fn muted(&self) -> Result<bool, String> { Ok(self.muted.get()) }
        fn set_level(&self, value: f32) -> Result<(), String> {
            self.writes.set(self.writes.get() + 1);
            if self.writes.get() == self.fail_on { return Err("Simulated device loss".into()); }
            self.level.set(value); Ok(())
        }
        fn set_muted(&self, value: bool) -> Result<(), String> {
            self.mute_writes.set(self.mute_writes.get() + 1); self.muted.set(value); Ok(())
        }
    }

    #[test]
    fn partial_device_failure_restores_levels_without_touching_mutes() {
        let targets = [Fake::new(0.7, true, 0), Fake::new(0.8, false, 1)];
        let committed = Cell::new(false);
        assert!(transact_volume(&targets, Some(0.3), None, || { committed.set(true); Ok(()) }).is_err());
        assert!(!committed.get());
        assert_eq!((targets[0].level.get(), targets[1].level.get()), (0.7, 0.8));
        assert_eq!((targets[0].mute_writes.get(), targets[1].mute_writes.get()), (0, 0));
        assert!(targets[0].muted.get());
    }

    #[test]
    fn failed_commit_preserves_a_mute_that_changed_during_the_command() {
        let targets = [Fake::new(0.9, false, 0)];
        assert!(transact_volume(&targets, Some(0.4), None, || {
            targets[0].muted.set(true);
            Err("Simulated Panic/profile revision or failed save".into())
        }).is_err());
        assert_eq!(targets[0].level.get(), 0.9);
        assert!(targets[0].muted.get());
        assert_eq!(targets[0].mute_writes.get(), 0);
    }

    #[test]
    fn mute_command_never_changes_level_and_commits_once() {
        let targets = [Fake::new(0.6, false, 0)];
        let commits = Cell::new(0);
        transact_volume(&targets, None, Some(true), || { commits.set(commits.get() + 1); Ok(()) }).unwrap();
        assert!(targets[0].muted.get());
        assert_eq!((targets[0].level.get(), targets[0].writes.get(), commits.get()), (0.6, 0, 1));
    }

    #[test]
    fn failed_rollback_is_reported_instead_of_claiming_restoration() {
        let targets = [Fake::new(0.7, true, 2)];
        let error = transact_volume(&targets, Some(0.2), None, || Err("Simulated disk failure".into())).unwrap_err();
        assert!(error.contains("rollback was incomplete"));
        assert_eq!(targets[0].level.get(), 0.2);
        assert!(targets[0].muted.get());
    }
}
