#![windows_subsystem = "windows"]

use std::time::Duration;

use anyhow::Context;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::Sample;

fn main() -> Result<(), anyhow::Error> {
    loop {
        let host = cpal::default_host();
        let device = host.default_output_device().context("no output device available")?;
        let config = device.default_output_config().context("no default output config")?;

        let channels = config.channels() as usize;
        let stream = device.build_output_stream(
            &config.into(),
            move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                for frame in data.chunks_mut(channels) {
                    for sample in frame.iter_mut() {
                        *sample = i16::EQUILIBRIUM;
                    }
                }
            },
            |err| eprintln!("an error occurred on the output stream: {}", err),
            None,
        )?;
        stream.play().context("could not play stream")?;

        std::thread::sleep(Duration::from_secs(30));
    }
}