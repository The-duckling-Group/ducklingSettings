use crate::models::{BluetoothDevice, BluetoothState};
use crate::system::run_cmd;

pub async fn load_bluetooth_state() -> Result<BluetoothState, String> {
    let show_out = run_cmd("bluetoothctl", &["show"]).await?;
    let powered = show_out
        .lines()
        .any(|l| l.trim().starts_with("Powered:") && l.contains("yes"));
    let scanning = show_out
        .lines()
        .any(|l| l.trim().starts_with("Discovering:") && l.contains("yes"));

    let devices_out = run_cmd("bluetoothctl", &["devices"]).await.unwrap_or_default();
    let paired_out = run_cmd("bluetoothctl", &["devices", "Paired"])
        .await
        .unwrap_or_default();
    let connected_out = run_cmd("bluetoothctl", &["devices", "Connected"])
        .await
        .unwrap_or_default();

    let mut devices = Vec::new();
    for line in devices_out.lines() {
        if let Some(rest) = line.strip_prefix("Device ") {
            let mut parts = rest.splitn(2, ' ');
            let Some(mac) = parts.next() else {
                continue;
            };
            let name = parts.next().unwrap_or(mac).trim().to_string();
            let paired = paired_out.contains(mac);
            let connected = connected_out.contains(mac);
            devices.push(BluetoothDevice {
                mac: mac.to_string(),
                name,
                paired,
                connected,
            });
        }
    }

    devices.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then_with(|| b.paired.cmp(&a.paired))
            .then_with(|| a.name.cmp(&b.name))
    });

    Ok(BluetoothState {
        powered,
        scanning,
        devices,
    })
}

pub async fn set_power(enable: bool) -> Result<String, String> {
    let arg = if enable { "on" } else { "off" };
    run_cmd("bluetoothctl", &["power", arg]).await?;
    Ok(if enable {
        "Bluetooth eingeschaltet".to_string()
    } else {
        "Bluetooth ausgeschaltet".to_string()
    })
}

pub async fn scan_devices() -> Result<String, String> {
    run_cmd("bluetoothctl", &["--timeout", "6", "scan", "on"]).await?;
    Ok("Bluetooth-Scan abgeschlossen".to_string())
}

pub async fn pair_and_connect(mac: String) -> Result<String, String> {
    let _ = run_cmd("bluetoothctl", &["pair", &mac]).await;
    let _ = run_cmd("bluetoothctl", &["trust", &mac]).await;
    run_cmd("bluetoothctl", &["connect", &mac]).await?;
    Ok(format!("Gerät {} verbunden", mac))
}

pub async fn disconnect_device(mac: String) -> Result<String, String> {
    run_cmd("bluetoothctl", &["disconnect", &mac]).await?;
    Ok(format!("Gerät {} getrennt", mac))
}

pub async fn remove_device(mac: String) -> Result<String, String> {
    run_cmd("bluetoothctl", &["remove", &mac]).await?;
    Ok(format!("Gerät {} entfernt", mac))
}
