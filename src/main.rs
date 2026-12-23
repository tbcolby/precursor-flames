#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

//! IFS Fractals for Precursor. Presets, viewport fitting and the sliced chaos
//! game live in `flames-core` (host-tested). This file routes messages; the
//! pump runs only while a fractal is still rendering and the app is in front.

mod app;

use num_traits::{FromPrimitive, ToPrimitive};
use precursor_appkit::{app as kit, keys, pump, rng};

/// xous-names server name. Any unique string; NOT the GAM app name.
const SERVER_NAME: &str = "_IFS Fractals_";

/// Delay between render slices (one slice is a few thousand iterations).
const PUMP_MS: usize = 40;

#[derive(Debug, num_derive::FromPrimitive, num_derive::ToPrimitive)]
pub(crate) enum AppOp {
    Redraw = 0,
    Rawkeys,
    FocusChange,
    /// Blocking scalar from the pump; answered with `pump::ack`.
    Tick,
    Quit,
}

fn main() -> ! {
    log_server::init_wait().unwrap();
    log::set_max_level(log::LevelFilter::Info);
    log::info!("flames PID is {}", xous::process::id());

    let xns = xous_names::XousNames::new().unwrap();
    let sid = xns.register_name(SERVER_NAME, None).expect("can't register server");

    // GAM app name comes from apps/manifest.json key "flames".
    let reg = kit::register(
        &xns,
        sid,
        gam::APP_NAME_FLAMES,
        gam::UxType::Framebuffer,
        kit::Opcodes {
            redraw: AppOp::Redraw.to_u32().unwrap(),
            rawkeys: Some(AppOp::Rawkeys.to_u32().unwrap()),
            focus_change: Some(AppOp::FocusChange.to_u32().unwrap()),
            got_input: None,
        },
    );

    let trng = rng::Trng::new(&xns).expect("can't connect to TRNG");
    let pump = pump::Pump::spawn(xous::connect(sid).unwrap(), AppOp::Tick.to_usize().unwrap(), PUMP_MS);
    let mut app = app::App::new(reg.screen.buffered(), trng);
    let mut foreground = true;

    loop {
        let msg = xous::receive_message(sid).unwrap();
        match FromPrimitive::from_usize(msg.body.id()) {
            Some(AppOp::Redraw) => {
                // GAM asks when something else has been on the screen.
                app.screen().invalidate();
                app.draw();
            }
            Some(AppOp::Rawkeys) => xous::msg_scalar_unpack!(msg, k1, k2, k3, k4, {
                for key in keys::decode_rawkeys([k1, k2, k3, k4]) {
                    if app.on_key(key) == app::Action::Leave {
                        kit::leave(app.screen());
                    }
                }
                app.draw();
            }),
            Some(AppOp::FocusChange) => xous::msg_scalar_unpack!(msg, code, _, _, _, {
                app.screen().invalidate();
                match kit::focus_state(code) {
                    gam::FocusState::Foreground => {
                        foreground = true;
                        app.on_foreground();
                    }
                    gam::FocusState::Background => foreground = false,
                }
            }),
            Some(AppOp::Tick) => {
                app.on_tick();
                pump::ack(&msg);
            }
            Some(AppOp::Quit) => break,
            None => log::warn!("unknown opcode {:?}", msg.body.id()),
        }
        // Nothing ticks unless a render is in progress in the foreground.
        if foreground && app.wants_tick() {
            pump.run();
        } else {
            pump.stop();
        }
    }
    pump.quit();
    kit::shutdown(&xns, sid)
}
