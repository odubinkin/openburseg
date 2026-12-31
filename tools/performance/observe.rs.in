        let events = format!("{:?}{:?}{:?}{:?}{:?}{:?}{}", a.report, a.input, a.passes,
                             a.sound, a.logical_camera, a.region, a.stage);
        info!("perf campaign {n} tick={} state={} events={} classic={} extended={}",
              a.display_tick, blake3::hash(&a.state), blake3::hash(events.as_bytes()),
              blake3::hash(&gpu.bytes), blake3::hash(&output.bytes));
