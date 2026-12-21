mod autostart;
mod input;
mod mirror;
mod overlays;
mod run;
mod vr;

use linuxvr_viewshot_layer::log;

const LOCK_PORT: u16 = 47933;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--remove-autostart") {
        std::process::exit(remove_autostart());
    }
    let Ok(_lock) = std::net::UdpSocket::bind(("127.0.0.1", LOCK_PORT)) else {
        log!("viewshot-steamvr läuft schon");
        return;
    };
    if let Err(e) = run::run() {
        log!("viewshot-steamvr: {e}");
        eprintln!("viewshot-steamvr: {e}");
        std::process::exit(1);
    }
}

fn remove_autostart() -> i32 {
    match vr::Vr::init() {
        Ok(vr) => {
            let r = autostart::register(&vr, false);
            vr.shutdown();
            i32::from(r.is_err())
        }
        Err(e) => {
            eprintln!("SteamVR läuft nicht: {e}");
            1
        }
    }
}
