use corebluetooth::prelude::*;
use std::{error::Error, sync::mpsc};

const LOCAL_NAME: &str = "RoomSensor";

enum Event {
    State(PeripheralManagerState),
    AdvertisingStarted(Option<BluetoothErrorInfo>),
}

fn main() -> Result<(), Box<dyn Error>> {
    // CoreBluetooth delivers callbacks on a background queue.
    let (sender, events) = mpsc::channel();
    let state_sender = sender.clone();
    let callbacks = PeripheralManagerCallbacks::new()
        .on_state(move |state, _| {
            let _ = state_sender.send(Event::State(state));
        })
        .on_start_advertising(move |error| {
            let _ = sender.send(Event::AdvertisingStarted(error));
        });

    println!("Waiting for Bluetooth. Allow access if macOS asks.");
    let manager = PeripheralManager::with_callbacks(callbacks)?;
    let advertisement = AdvertisementData::new().with_local_name(LOCAL_NAME);

    loop {
        use PeripheralManagerState::*;
        match events.recv()? {
            Event::State(PoweredOn) => manager.start_advertising(&advertisement)?,
            Event::State(Unknown | Resetting) => continue,
            Event::State(PoweredOff) => return Err("Turn on Bluetooth and run again.".into()),
            Event::State(Unauthorized) => {
                return Err("Allow Bluetooth access for your terminal in System Settings.".into());
            }
            Event::State(Unsupported) => return Err("BLE advertising is unsupported.".into()),
            Event::AdvertisingStarted(Some(error)) => return Err(error.message.into()),
            Event::AdvertisingStarted(None) => {
                println!("Advertising {LOCAL_NAME}. Press Ctrl-C to stop.");
            }
        }
    }
}
