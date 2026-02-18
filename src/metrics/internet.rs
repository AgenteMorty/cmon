use sysinfo::Networks;
use std::time::Instant;

#[derive(Clone, Debug, Default)]
pub struct InternetSpeed {
    pub download_bytes_sec: u64,
    pub upload_bytes_sec: u64,
    pub total_received: u64,
    pub total_transmitted: u64,
}

pub struct InternetCollector {
    networks: Networks,
    last_received: u64,
    last_transmitted: u64,
    last_time: Instant,
}

impl InternetCollector {
    pub fn new() -> Self {
        let networks = Networks::new_with_refreshed_list();
        let (rx, tx) = sum_bytes(&networks);
        Self {
            networks,
            last_received: rx,
            last_transmitted: tx,
            last_time: Instant::now(),
        }
    }

    pub fn collect(&mut self) -> InternetSpeed {
        self.networks.refresh(true);

        let (rx, tx) = sum_bytes(&self.networks);
        let elapsed = self.last_time.elapsed().as_secs_f64();

        let speed = if elapsed > 0.0 {
            let drx = rx.saturating_sub(self.last_received);
            let dtx = tx.saturating_sub(self.last_transmitted);
            InternetSpeed {
                download_bytes_sec: (drx as f64 / elapsed) as u64,
                upload_bytes_sec: (dtx as f64 / elapsed) as u64,
                total_received: rx,
                total_transmitted: tx,
            }
        } else {
            InternetSpeed {
                download_bytes_sec: 0,
                upload_bytes_sec: 0,
                total_received: rx,
                total_transmitted: tx,
            }
        };

        self.last_received = rx;
        self.last_transmitted = tx;
        self.last_time = Instant::now();

        speed
    }
}

fn sum_bytes(networks: &Networks) -> (u64, u64) {
    let mut total_rx: u64 = 0;
    let mut total_tx: u64 = 0;
    for (_name, data) in networks.iter() {
        total_rx += data.total_received();
        total_tx += data.total_transmitted();
    }
    (total_rx, total_tx)
}
