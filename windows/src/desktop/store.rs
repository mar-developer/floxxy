//! Package identity is required here. Never fall back to the free app's Run key.
use super::*;
use windows::{
    ApplicationModel::{
        Activation::ActivationKind, AppInstance, StartupTask, StartupTaskState as State,
    },
    Storage::ApplicationData,
    core::h,
};

pub(super) fn store_settings() -> Result<PathBuf> {
    let folder = ApplicationData::Current()?.LocalFolder()?.Path()?;
    let file = PathBuf::from(folder.to_os_string()).join("settings.txt");
    if let Ok(previous) = settings_file() {
        Settings::import_once(&file, &previous);
    }
    Ok(file)
}

pub(super) fn should_reopen() -> bool {
    // Direct executable launches may have no activation information.
    let kind = AppInstance::GetActivatedEventArgs()
        .and_then(|args| args.Kind())
        .ok();
    reopen_for(kind)
}

fn reopen_for(kind: Option<ActivationKind>) -> bool {
    kind != Some(ActivationKind::StartupTask)
}

fn task() -> windows::core::Result<StartupTask> {
    StartupTask::GetAsync(h!("FloxxyStartup"))?.join()
}

pub(super) fn startup_enabled() -> bool {
    matches!(
        task().and_then(|t| t.State()),
        Ok(State::Enabled | State::EnabledByPolicy)
    )
}

fn check_state(state: State, enable: bool) -> Result<()> {
    match state {
        State::Enabled | State::EnabledByPolicy if enable => Ok(()),
        State::Disabled | State::DisabledByUser | State::DisabledByPolicy if !enable => Ok(()),
        State::DisabledByUser => Err("Turn Floxxy on in Settings under Apps, then Startup.".into()),
        State::DisabledByPolicy | State::EnabledByPolicy => {
            Err("Your organization manages this setting.".into())
        }
        _ => Err("Windows didn’t apply the change.".into()),
    }
}

pub(super) fn startup(enable: bool) -> Result<()> {
    let task = task()?;
    let state = match (task.State()?, enable) {
        (State::Disabled, true) => task.RequestEnableAsync()?.join()?,
        (State::Enabled, false) => {
            task.Disable()?;
            task.State()?
        }
        (state, _) => state,
    };
    check_state(state, enable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_sign_in_is_silent() {
        assert!(!reopen_for(Some(ActivationKind::StartupTask)));
        assert!(reopen_for(Some(ActivationKind::Launch)));
        assert!(reopen_for(None));
    }

    #[test]
    fn respect_windows_and_policy() {
        assert!(check_state(State::Enabled, true).is_ok());
        assert!(check_state(State::Disabled, false).is_ok());
        assert!(check_state(State::EnabledByPolicy, false).is_err());
        assert!(check_state(State::DisabledByPolicy, true).is_err());
        let message = check_state(State::DisabledByUser, true)
            .unwrap_err()
            .to_string();
        assert!(message.contains("Settings under Apps, then Startup"));
    }
}
