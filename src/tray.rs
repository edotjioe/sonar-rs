//! `sonar-rs --tray`: the tray icon (StatusNotifierItem over D-Bus), autostarted at login as its own
//! small process. Its menu launches sonar-window.py, so the WebKit windows run (and quit) on their own.

use ksni::blocking::TrayMethods;
use ksni::menu::StandardItem;
use std::path::PathBuf;

struct Tray {
    script: PathBuf,
}

impl Tray {
    fn launch(&self, args: &[&str]) {
        match std::process::Command::new(&self.script).args(args).spawn() {
            Ok(mut child) => drop(std::thread::spawn(move || child.wait())), // reap it: no zombie
            Err(e) => eprintln!("can't start {}: {e}", self.script.display()),
        }
    }
}

impl ksni::Tray for Tray {
    const MENU_ON_ACTIVATE: bool = true; // left click opens the menu, like the AppIndicator one did

    fn id(&self) -> String {
        "dev.sonar".into()
    }

    fn title(&self) -> String {
        "Sonar".into()
    }

    fn icon_name(&self) -> String {
        "sonar".into()
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        let item = |label: &str, activate: Box<dyn Fn(&mut Self) + Send>| StandardItem { label: label.into(), activate, ..Default::default() }.into();
        vec![
            item("Open Sonar", Box::new(|t: &mut Self| t.launch(&[]))),
            item("Overlay", Box::new(|t: &mut Self| t.launch(&["--toggle"]))),
            item("Quit", Box::new(|_: &mut Self| std::process::exit(0))),
        ]
    }
}

pub fn run() {
    // the binary is <repo>/target/release/sonar-rs; sonar-window.py sits in <repo>
    let exe = std::env::current_exe().expect("can't find own path");
    let script = exe.ancestors().nth(3).expect("binary not in <repo>/target/release").join("sonar-window.py");
    match (Tray { script }).spawn() {
        // the service runs on its own thread; Quit exits the process, so just wait here
        Ok(handle) => {
            while !handle.is_closed() {
                std::thread::sleep(std::time::Duration::from_secs(5));
            }
        }
        Err(e) => eprintln!("no tray: {e}"), // no tray host (StatusNotifierWatcher): nothing to show, don't linger
    }
}
