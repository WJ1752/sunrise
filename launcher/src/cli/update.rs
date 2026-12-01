//! `update`: the update check for Sunrise and the launcher, and installing what is newer.
use super::*;

pub(super) fn update(check: bool, as_json: bool) -> Result<(), Error> {
    let updates = backend::check_updates();
    // A feed that couldn't be read is never "up to date": its error is printed, and the command fails after the other feed's result.
    let failed = || match (&updates.sunrise_error, &updates.launcher_error) {
        (None, None) => Ok(()),
        (Some(e), None) => Err(trf(
            "Sunrise's update check failed: {error}",
            &[("error", e)],
        )),
        (None, Some(e)) => Err(trf(
            "The launcher's update check failed: {error}",
            &[("error", &e.to_string())],
        )),
        (Some(s), Some(l)) => Err(trf(
            "Both update checks failed: Sunrise's ({game}) and the launcher's ({launcher})",
            &[("game", s), ("launcher", &l.to_string())],
        )),
    };
    if as_json && check {
        let mut report = serde_json::json!({
            "sunrise": updates.sunrise.as_ref().map(|r| &r.tag),
            "launcher": updates.launcher.as_ref().and_then(|r| backend::launcher_version(&r.tag)),
            "launcher_current": backend::VERSION,
            "sunrise_error": updates.sunrise_error,
            "launcher_error": updates.launcher_error,
        });
        if let Some(url) = backend::MANUAL_LAUNCHER_RELEASES {
            report["launcher_update_url"] = url.into();
        }
        json(report);
        return failed().map_err(Error::from);
    }
    match &updates.sunrise {
        None if updates.sunrise_error.is_some() => println!("{}", tr("Sunrise: not checked.")),
        None => println!("{}", tr("Sunrise: up to date.")),
        Some(r) if check => println!(
            "{}",
            trf("Sunrise: {version} is available.", &[("version", &r.tag)])
        ),
        Some(r) => {
            let tag = backend::install_tag(
                &r.tag,
                true,
                progress(trf("Installing {version}", &[("version", &r.tag)])),
            )?;
            println!("{}", trf("Sunrise: installed {tag}.", &[("tag", &tag)]));
        }
    }
    if let Some(url) = backend::MANUAL_LAUNCHER_RELEASES {
        println!(
            "{}",
            trf(
                "Sunrise Launcher {version}",
                &[("version", backend::VERSION)]
            )
        );
        println!(
            "{} {url}",
            tr("Download launcher updates manually from GitHub.")
        );
        return failed().map_err(Error::from);
    }
    match &updates.launcher {
        None if updates.launcher_error.is_some() => println!("{}", tr("Launcher: not checked.")),
        None => println!(
            "{}",
            trf(
                "Launcher: {version} is up to date.",
                &[("version", backend::VERSION)]
            )
        ),
        Some(r) => {
            let version = backend::launcher_version(&r.tag).unwrap_or_default();
            if check {
                println!(
                    "{}",
                    trf(
                        "Launcher: {version} is available (this is {current}).",
                        &[("version", version), ("current", backend::VERSION)]
                    )
                );
            } else if !backend::self_update_allowed() {
                println!(
                    "{}",
                    trf(
                        "Launcher: {version} is available; this build does not replace itself.",
                        &[("version", version)]
                    )
                );
            } else {
                backend::self_update(
                    r,
                    progress(trf(
                        "Updating the launcher to {version}",
                        &[("version", version)],
                    )),
                )?;
                println!(
                    "{}",
                    trf(
                        "Launcher: updated to {version}. Restart the launcher to use it.",
                        &[("version", version)]
                    )
                );
            }
        }
    }
    failed().map_err(Error::from)
}
