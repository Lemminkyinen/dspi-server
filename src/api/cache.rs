use crate::device::models::FilterPacket;
use crate::device::usb::DSPiManager;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::RwLock;

pub struct EqCache {
    filters: RwLock<HashMap<(u8, u8), FilterPacket>>,
    preamps: RwLock<HashMap<u8, f32>>,
}

impl EqCache {
    pub fn new() -> Self {
        Self {
            filters: RwLock::new(HashMap::new()),
            preamps: RwLock::new(HashMap::new()),
        }
    }

    pub async fn populate(&self, dspi: Arc<DSPiManager>) -> rusb::Result<()> {
        let mut new_filters = HashMap::new();
        let mut new_preamps = HashMap::new();

        // We try a reasonable range of channels and bands.
        // RP2350 supports 0-10 channels, RP2040 supports 0-6.
        // Bands are 0-9.
        for channel in 0..=10 {
            for band in 0..=9 {
                if let Ok(packet) = dspi.with_client(|c| c.get_eq_param(channel, band)).await {
                    new_filters.insert((channel, band), packet);
                }
            }

            if let Ok(gain) = dspi.with_client(|c| c.get_preamp_ch(channel)).await {
                new_preamps.insert(channel, gain);
            }
        }

        let filter_count = new_filters.len();
        let preamp_count = new_preamps.len();

        {
            let mut filters = self.filters.write().unwrap();
            *filters = new_filters;
        }
        {
            let mut preamps = self.preamps.write().unwrap();
            *preamps = new_preamps;
        }

        tracing::info!(
            "EQ cache populated: {} filters, {} preamps",
            filter_count,
            preamp_count
        );
        Ok(())
    }

    pub fn get_filter(&self, channel: u8, band: u8) -> Option<FilterPacket> {
        self.filters.read().unwrap().get(&(channel, band)).cloned()
    }

    pub fn get_all_filters(&self) -> Vec<FilterPacket> {
        self.filters.read().unwrap().values().cloned().collect()
    }

    pub fn set_filter(&self, packet: FilterPacket) {
        self.filters
            .write()
            .unwrap()
            .insert((packet.channel, packet.band), packet);
    }

    pub fn set_preamp(&self, channel: u8, gain: f32) {
        self.preamps.write().unwrap().insert(channel, gain);
    }

    pub fn get_preamp(&self, channel: u8) -> Option<f32> {
        self.preamps.read().unwrap().get(&channel).cloned()
    }
}
