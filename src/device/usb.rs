use crate::device::models::MatrixRoutePacket;

use super::constants as cnst;
use super::models::FilterPacket;
use rusb::{Context, DeviceHandle, Direction, Recipient, RequestType, UsbContext, request_type};
use std::time::Duration;
use tokio::sync::Mutex;

const VID: u16 = 0x2e8b;
const PID: u16 = 0xfeaa;
const TIMEOUT: Duration = Duration::from_millis(500);
const VENDOR_INTERFACE_INDEX: u16 = 2;

/// Internal helper to find and open the device on demand.
/// This makes the server resilient to USB hot-plugging.
struct UsbHandler {
    inner: DeviceHandle<Context>,
}

impl UsbHandler {
    fn new(vid: u16, pid: u16) -> Result<Self, rusb::Error> {
        let context = Context::new()?;
        let handle = context
            .open_device_with_vid_pid(vid, pid)
            .ok_or(rusb::Error::NoDevice)?;
        Ok(Self { inner: handle })
    }

    fn read_control(
        &self,
        request: u8,
        buf: &mut [u8],
        w_value: u16,
        w_index: u16,
    ) -> rusb::Result<usize> {
        let req_type = request_type(Direction::In, RequestType::Vendor, Recipient::Device);
        self.inner
            .read_control(req_type, request, w_value, w_index, buf, TIMEOUT)
    }

    fn write_control(
        &self,
        request: u8,
        buf: &[u8],
        w_value: u16,
        w_index: u16,
    ) -> rusb::Result<usize> {
        let req_type = request_type(Direction::Out, RequestType::Vendor, Recipient::Device);
        self.inner
            .write_control(req_type, request, w_value, w_index, buf, TIMEOUT)
    }
}

pub struct DSPiClient {
    vid: u16,
    pid: u16,
}

impl DSPiClient {
    pub fn new() -> Self {
        Self { vid: VID, pid: PID }
    }

    pub fn connect(self) -> Result<DSPiClientConnected, rusb::Error> {
        let handler = UsbHandler::new(self.vid, self.pid)?;
        Ok(DSPiClientConnected::new(handler))
    }
}

/// Manages the DSPi USB connection with support for hot-plugging.
///
/// The connection is (re)established lazily: if the device is not connected
/// when an operation is requested, a connection attempt is made first. If an
/// operation fails with an error that indicates the device is gone, the stale
/// handle is dropped so a later operation can reconnect.
pub struct DSPiManager {
    conn: Mutex<Option<DSPiClientConnected>>,
}

impl DSPiManager {
    pub fn new() -> Self {
        Self {
            conn: Mutex::new(None),
        }
    }

    /// Run `op` against the connected device, connecting first if needed.
    ///
    /// Returns `Err(rusb::Error::NoDevice)` when the device is not plugged in.
    pub async fn with_client<T>(
        &self,
        op: impl FnOnce(&DSPiClientConnected) -> rusb::Result<T>,
    ) -> rusb::Result<T> {
        let mut guard = self.conn.lock().await;

        if guard.is_none() {
            *guard = Some(DSPiClient::new().connect()?);
            println!("DSPi connected");
        }

        let client = guard.as_ref().expect("connection was just established");
        match op(client) {
            Err(err) if is_disconnect_error(err) => {
                *guard = None;
                println!("DSPi disconnected: {err}");
                Err(err)
            }
            result => result,
        }
    }

    /// Probe the device to verify it is still responsive, reconnecting if it
    /// was plugged back in since the last check.
    pub async fn check_connection(&self) -> bool {
        self.with_client(|c| c.get_sample_rate()).await.is_ok()
    }

    /// Reboots the device into its UF2 bootloader for a firmware update.
    ///
    /// The device disconnects as soon as it acts on this request, so the
    /// cached handle is dropped afterward regardless of the outcome —
    /// it would otherwise be reused as if still valid.
    pub async fn enter_bootloader(&self) -> rusb::Result<()> {
        let result = self.with_client(|c| c.enter_bootloader()).await;
        *self.conn.lock().await = None;
        result
    }
}

impl Default for DSPiManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Errors that mean the device handle is stale and must be reopened,
/// as opposed to transient errors (e.g. a timeout) on a healthy handle.
fn is_disconnect_error(err: rusb::Error) -> bool {
    matches!(
        err,
        rusb::Error::NoDevice | rusb::Error::Io | rusb::Error::NotFound | rusb::Error::Other
    )
}

pub struct DSPiClientConnected {
    handler: UsbHandler,
}

impl DSPiClientConnected {
    fn new(handler: UsbHandler) -> Self {
        Self { handler }
    }

    /// Get the device-side master volume
    /// `volume_db`: -128.0 to 0.0
    pub fn get_master_volume(&self) -> Result<f32, rusb::Error> {
        let mut buf = [0u8; 4];
        self.handler
            .read_control(cnst::REQ_GET_MASTER_VOLUME, &mut buf, 0, 0)?;
        Ok(f32::from_le_bytes(buf))
    }

    /// Set the device-side master volume
    /// `volume_db`: -128.0 to 0.0
    pub fn set_master_volume(&self, volume_db: f32) -> Result<(), rusb::Error> {
        // Convert f32 to 4 little-endian bytes
        let data = volume_db.to_le_bytes();
        self.handler
            .write_control(cnst::REQ_SET_MASTER_VOLUME, &data, 0, 0)?;
        Ok(())
    }

    /// Get the sampling rate. 44100, 48000 or 96000
    pub fn get_sample_rate(&self) -> rusb::Result<u32> {
        let mut buf = [0u8; 4];
        self.handler.read_control(
            cnst::REQ_GET_STATUS,
            &mut buf,
            cnst::STATUS_SAMPLE_RATE,
            VENDOR_INTERFACE_INDEX,
        )?;
        Ok(u32::from_le_bytes(buf))
    }

    /// Get the system temperature in Celsius
    pub fn get_system_temp(&self) -> rusb::Result<f32> {
        let mut buf = [0u8; 4];
        self.handler.read_control(
            cnst::REQ_GET_STATUS,
            &mut buf,
            cnst::STATUS_SYS_TEMP,
            VENDOR_INTERFACE_INDEX,
        )?;
        Ok(i32::from_le_bytes(buf) as f32 / 100.)
    }

    /// Set an EQ filter parameter
    /// Requires a fully populated FilterPacket
    pub fn set_eq_param(&self, packet: &FilterPacket) -> rusb::Result<()> {
        let data = packet.as_bytes();
        // DSPi expects the full EqParamPacket payload for SET; selector is unused.
        self.handler
            .write_control(cnst::REQ_SET_EQ_PARAM, &data, 0, VENDOR_INTERFACE_INDEX)?;

        Ok(())
    }

    /// Get an EQ filter parameter for a specific channel and band
    pub fn get_eq_param(&self, channel: u8, band: u8) -> rusb::Result<FilterPacket> {
        // DSPi GET returns one 4-byte scalar selected by:
        // wValue = (channel << 8) | (band << 4) | param
        // param: 0=type, 1=freq, 2=Q, 3=gain
        fn get_eq_scalar(
            handler: &UsbHandler,
            channel: u8,
            band: u8,
            param: u8,
        ) -> rusb::Result<[u8; 4]> {
            let selector = ((channel as u16) << 8) | ((band as u16) << 4) | (param as u16);
            let mut buf = [0u8; 4];
            handler.read_control(
                cnst::REQ_GET_EQ_PARAM,
                &mut buf,
                selector,
                VENDOR_INTERFACE_INDEX,
            )?;
            Ok(buf)
        }

        let t = u32::from_le_bytes(get_eq_scalar(&self.handler, channel, band, 0)?);
        let freq = f32::from_le_bytes(get_eq_scalar(&self.handler, channel, band, 1)?);
        let q = f32::from_le_bytes(get_eq_scalar(&self.handler, channel, band, 2)?);
        let gain_db = f32::from_le_bytes(get_eq_scalar(&self.handler, channel, band, 3)?);

        let filter_type = match (t & 0xFF) as u8 {
            0 => super::models::FilterType::Flat,
            1 => super::models::FilterType::Peak,
            2 => super::models::FilterType::LowShelf,
            3 => super::models::FilterType::HighShelf,
            4 => super::models::FilterType::LowPass,
            5 => super::models::FilterType::HighPass,
            _ => super::models::FilterType::Unknown,
        };

        Ok(FilterPacket {
            channel,
            band,
            filter_type,
            reserved: 0,
            freq,
            q,
            gain_db,
        })
    }

    /// Set a routing crosspoint in the Matrix Mixer
    pub fn set_matrix_route(&self, packet: &MatrixRoutePacket) -> rusb::Result<()> {
        let data = packet.as_bytes();
        self.handler
            .write_control(cnst::REQ_SET_MATRIX_ROUTE, &data, 0, 0)?;
        Ok(())
    }

    /// Read the current state of a specific Matrix crosspoint
    /// wValue = Input channel (0 or 1)
    /// wIndex = Output slot (0 to 8)
    pub fn get_matrix_route(&self, input: u8, output: u8) -> rusb::Result<MatrixRoutePacket> {
        let mut buf = [0u8; 8];

        self.handler.read_control(
            cnst::REQ_GET_MATRIX_ROUTE,
            &mut buf,
            input as u16,
            output as u16,
        )?;

        Ok(MatrixRoutePacket::from_bytes(&buf))
    }

    /// Reads the global preamp gain in dB.
    ///
    /// This returns the DSP-wide preamp value used before later processing stages.
    ///
    /// # Errors
    ///
    /// Returns a `rusb::Error` if the USB control transfer fails or the device
    /// is unavailable.
    pub fn get_preamp(&self) -> rusb::Result<f32> {
        let mut buf = [0u8; 4];
        self.handler
            .read_control(cnst::REQ_GET_PREAMP, &mut buf, 0, 0)?;
        Ok(f32::from_le_bytes(buf))
    }

    /// Sets the global preamp gain in dB.
    ///
    /// Use negative values to create headroom before EQ boosts.
    ///
    /// # Parameters
    ///
    /// - `gain_db`: Global preamp gain in decibels.
    ///
    /// # Errors
    ///
    /// Returns a `rusb::Error` if the USB control transfer fails or the device
    /// is unavailable.
    pub fn set_preamp(&self, gain_db: f32) -> rusb::Result<()> {
        let data = gain_db.to_le_bytes();
        self.handler
            .write_control(cnst::REQ_SET_PREAMP, &data, 0, 0)?;
        Ok(())
    }

    /// Reads the per-channel preamp gain in dB.
    ///
    /// The channel is passed through `wValue` as required by the DSPi protocol.
    ///
    /// # Parameters
    ///
    /// - `channel`: Target channel index.
    ///
    /// # Errors
    ///
    /// Returns a `rusb::Error` if the USB control transfer fails or the device
    /// is unavailable.
    pub fn get_preamp_ch(&self, channel: u8) -> rusb::Result<f32> {
        let mut buf = [0u8; 4];
        self.handler
            .read_control(cnst::REQ_GET_PREAMP_CH, &mut buf, channel as u16, 0)?;
        Ok(f32::from_le_bytes(buf))
    }

    /// Sets the per-channel preamp gain in dB.
    ///
    /// The channel is passed through `wValue` as required by the DSPi protocol.
    ///
    /// # Parameters
    ///
    /// - `channel`: Target channel index.
    /// - `gain_db`: Preamp gain for that channel in decibels.
    ///
    /// # Errors
    ///
    /// Returns a `rusb::Error` if the USB control transfer fails or the device
    /// is unavailable.
    pub fn set_preamp_ch(&self, channel: u8, gain_db: f32) -> rusb::Result<()> {
        let data = gain_db.to_le_bytes();
        self.handler
            .write_control(cnst::REQ_SET_PREAMP_CH, &data, channel as u16, 0)?;
        Ok(())
    }

    pub fn get_bypass(&self) -> rusb::Result<bool> {
        let mut buf = [0u8; 1];
        self.handler
            .read_control(cnst::REQ_GET_BYPASS, &mut buf, 0, 0)?;
        Ok(buf[0] != 0)
    }

    pub fn set_bypass(&self, enabled: bool) -> rusb::Result<()> {
        let data = [if enabled { 1 } else { 0 }];
        self.handler
            .write_control(cnst::REQ_SET_BYPASS, &data, 0, 0)?;
        Ok(())
    }

    /// Reboots the device into its UF2 bootloader for a firmware update.
    ///
    /// The device disconnects as soon as it acts on this request, so a
    /// `NoDevice`/`Pipe`/`Io` error from the transfer itself is expected
    /// and is treated as success rather than a failure.
    ///
    /// # Errors
    ///
    /// Returns a `rusb::Error` if the transfer fails for a reason other
    /// than the device dropping off the bus.
    pub fn enter_bootloader(&self) -> rusb::Result<()> {
        let mut buf = [0u8; 1];
        match self
            .handler
            .read_control(cnst::REQ_ENTER_BOOTLOADER, &mut buf, 0, 0)
        {
            Ok(_) => Ok(()),
            Err(err) if is_disconnect_error(err) => Ok(()),
            Err(err) => Err(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DSPiClient;

    #[test]
    fn test_usb() {
        let client = DSPiClient::new();
        let client = client.connect().unwrap();

        let volume = client.get_master_volume().unwrap();
        println!("{volume}");
        client.set_master_volume(0.).unwrap();
        let volume = client.get_master_volume().unwrap();
        println!("{volume}");

        let sample_rate = client.get_sample_rate().unwrap();
        println!("{sample_rate}");

        let temp = client.get_system_temp().unwrap();
        println!("{temp}");

        let eq_param = client.get_eq_param(0, 0).unwrap();
        println!("{eq_param:?}");

        let preamp_global = client.get_preamp().unwrap();
        println!("{preamp_global}");

        let preamp_ch0 = client.get_preamp_ch(0).unwrap();
        println!("{preamp_ch0}");

        client.set_preamp_ch(0, -0.).unwrap();
        let preamp_ch0 = client.get_preamp_ch(0).unwrap();
        println!("{preamp_ch0}");
    }
}
