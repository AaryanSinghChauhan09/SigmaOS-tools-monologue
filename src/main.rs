#![forbid(unsafe_code)]
//! SigmaOS-tools-monologue — webcam profile selection & trim CLI.
//!
//! Commands:
//!   profile <cam> <mic> <WxH@fps> [WxH@fps ...]
//!        pick best_profile() (highest resolution among fps>=15)
//!        and report is_preferred()
//!   trim <start_sec> <end_sec>   validate a TrimRange, print duration

use sigmaos_tools_monologue::{DeviceSelector, TrimRange, VideoProfile};
use std::process::ExitCode;

fn parse_profile(s: &str) -> Result<VideoProfile, String> {
    let (wh, fps) = s.split_once('@').ok_or("profile needs WxH@fps")?;
    let (w, h) = wh.split_once('x').ok_or("bad WxH")?;
    Ok(VideoProfile::new(
        w.parse().map_err(|_| "bad width")?,
        h.parse().map_err(|_| "bad height")?,
        fps.parse().map_err(|_| "bad fps")?,
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: monologue profile <cam> <mic> <WxH@fps>... | trim <start> <end>");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "profile" => {
            if args.len() < 5 {
                eprintln!("usage: monologue profile <cam> <mic> <WxH@fps>...");
                return ExitCode::from(2);
            }
            let mut sel = DeviceSelector::new(&args[1], &args[2]);
            for spec in &args[3..] {
                match parse_profile(spec) {
                    Ok(p) => sel.add_profile(p),
                    Err(e) => {
                        eprintln!("bad profile {spec:?}: {e}");
                        return ExitCode::from(2);
                    }
                }
            }
            match sel.best_profile() {
                Some(p) => {
                    println!(
                        "cam={} mic={} best={}x{}@{} preferred={}",
                        sel.camera_id(),
                        sel.mic_id(),
                        p.width,
                        p.height,
                        p.fps,
                        p.is_preferred()
                    );
                    ExitCode::SUCCESS
                }
                None => {
                    eprintln!("no profile with fps>=15");
                    ExitCode::FAILURE
                }
            }
        }
        "trim" => {
            if args.len() < 3 {
                eprintln!("usage: monologue trim <start_sec> <end_sec>");
                return ExitCode::from(2);
            }
            let (Ok(s), Ok(e)) = (args[1].parse::<f64>(), args[2].parse::<f64>()) else {
                eprintln!("bad numeric args");
                return ExitCode::from(2);
            };
            match TrimRange::new(s, e) {
                Ok(r) => {
                    println!(
                        "trim {:.2}s..{:.2}s duration={:.2}s",
                        r.start_sec,
                        r.end_sec,
                        r.duration()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
