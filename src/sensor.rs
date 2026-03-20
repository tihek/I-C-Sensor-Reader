use crate::error::MonitorError;

#[derive(Default, Clone)]
pub struct HardwareTemperatures {
    pub cpu: String,
    pub gpu: String,
    pub ssd: String,
}

#[cfg(target_os = "windows")]
mod platform {
    use super::{HardwareTemperatures, MonitorError};
    use reqwest::blocking::Client;
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct LhmNode {
        #[serde(rename = "Text", default)]
        text: String,
        #[serde(rename = "Value", default)]
        value: String,
        #[serde(rename = "Children", default)]
        children: Vec<LhmNode>,
    }

    pub fn fetch_temperatures() -> Result<HardwareTemperatures, MonitorError> {
        let client = Client::new();

        let root: LhmNode = client
            .get("http://localhost:8085/data.json")
            .send()
            .map_err(|e| MonitorError::RequestError(e.to_string()))?
            .error_for_status()
            .map_err(|e| MonitorError::RequestError(e.to_string()))?
            .json()
            .map_err(|e| MonitorError::ParseError(e.to_string()))?;

        let mut temps = HardwareTemperatures {
            cpu: "not found".to_string(),
            gpu: "not found".to_string(),
            ssd: "not found".to_string(),
        };

        let mut path = Vec::new();
        collect_temperatures(&root, &mut path, &mut temps);

        Ok(temps)
    }

    fn collect_temperatures(
        node: &LhmNode,
        path: &mut Vec<String>,
        temps: &mut HardwareTemperatures,
    ) {
        if !node.text.is_empty() {
            path.push(node.text.clone());
        }

        let current_path = path.join(" > ").to_lowercase();
        let current_text = node.text.to_lowercase();

        if (current_path.contains("amd ryzen")
            || current_path.contains("intel core")
            || current_path.contains("cpu"))
            && (current_text.contains("tctl")
            || current_text.contains("tdie")
            || current_text.contains("package"))
            && node.value.contains("°C")
        {
            temps.cpu = node.value.clone();
        }

        if (current_path.contains("nvidia")
            || current_path.contains("radeon")
            || current_path.contains("gpu"))
            && current_path.contains("temperatures")
            && current_text.contains("gpu core")
            && node.value.contains("°C")
        {
            temps.gpu = node.value.clone();
        }

        if (current_path.contains("ssd")
            || current_path.contains("nvme")
            || current_path.contains("intel ssd")
            || current_path.contains("kingston")
            || current_path.contains("samsung"))
            && current_path.contains("temperatures")
            && current_text.contains("composite temperature")
            && node.value.contains("°C")
        {
            temps.ssd = node.value.clone();
        }

        for child in &node.children {
            collect_temperatures(child, path, temps);
        }

        if !node.text.is_empty() {
            path.pop();
        }
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::{HardwareTemperatures, MonitorError};
    use std::fs;
    use std::path::{Path, PathBuf};

    pub fn fetch_temperatures() -> Result<HardwareTemperatures, MonitorError> {
        let hwmons = list_hwmon_dirs()
            .map_err(|e| MonitorError::IoError(format!("cannot read /sys/class/hwmon: {e}")))?;

        let cpu = find_temp_for(&hwmons, &["k10temp", "coretemp", "x86_pkg_temp", "cpu"])
            .unwrap_or_else(|| "not found".to_string());

        let gpu = find_temp_for(&hwmons, &["amdgpu", "radeon", "gpu"])
            .unwrap_or_else(|| "not found".to_string());

        let ssd = find_temp_for(&hwmons, &["nvme"])
            .unwrap_or_else(|| "not found".to_string());

        Ok(HardwareTemperatures { cpu, gpu, ssd })
    }

    fn list_hwmon_dirs() -> std::io::Result<Vec<PathBuf>> {
        let mut dirs = Vec::new();
        for entry in fs::read_dir("/sys/class/hwmon")? {
            let entry = entry?;
            dirs.push(entry.path());
        }
        Ok(dirs)
    }

    fn find_temp_for(hwmons: &[PathBuf], name_patterns: &[&str]) -> Option<String> {
        for hwmon in hwmons {
            let name = read_trimmed(hwmon.join("name"))?.to_lowercase();

            let name_match = name_patterns.iter().any(|p| name.contains(p));
            if !name_match {
                continue;
            }

            if let Some(temp) = read_best_temp_from_hwmon(hwmon, &name) {
                return Some(temp);
            }
        }
        None
    }

    fn read_best_temp_from_hwmon(hwmon: &Path, sensor_name: &str) -> Option<String> {
        let mut candidates: Vec<(i32, f32)> = Vec::new();

        for i in 1..=10 {
            let input = hwmon.join(format!("temp{}_input", i));
            if !input.exists() {
                continue;
            }

            let raw = read_trimmed(&input)?;
            let milli_c = raw.parse::<f32>().ok()?;
            let c = milli_c / 1000.0;

            let label_path = hwmon.join(format!("temp{}_label", i));
            let label = read_trimmed(label_path).unwrap_or_default().to_lowercase();

            let score = score_temp(sensor_name, &label);
            candidates.push((score, c));
        }

        candidates.sort_by(|a, b| b.0.cmp(&a.0));

        candidates.first().map(|(_, c)| format!("{c:.1} °C"))
    }

    fn score_temp(sensor_name: &str, label: &str) -> i32 {
        let mut score = 0;

        if sensor_name.contains("k10temp") || sensor_name.contains("coretemp") {
            score += 50;
        }
        if sensor_name.contains("amdgpu") || sensor_name.contains("radeon") {
            score += 50;
        }
        if sensor_name.contains("nvme") {
            score += 50;
        }

        if label.contains("package") || label.contains("tdie") || label.contains("tctl") {
            score += 100;
        }
        if label.contains("edge") || label.contains("junction") || label.contains("gpu") {
            score += 80;
        }
        if label.contains("composite") {
            score += 100;
        }

        score
    }

    fn read_trimmed<P: AsRef<Path>>(path: P) -> Option<String> {
        fs::read_to_string(path).ok().map(|s| s.trim().to_string())
    }
}

pub fn fetch_temperatures() -> Result<HardwareTemperatures, MonitorError> {
    platform::fetch_temperatures()
}