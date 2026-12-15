use serde::{Deserialize, Serialize};

use crate::support::consts::net::{
    DEVICE_AGENT, DEVICE_BRANDS, DEVICE_LANGUAGE, DEVICE_MOBILE, DEVICE_PLATFORM,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub agent: String,
    pub brands: String,
    pub platform: String,
    pub language: String,
    pub mobile: String,
}

impl Device {
    pub fn plain() -> Device {
        Device {
            agent: DEVICE_AGENT.to_string(),
            brands: DEVICE_BRANDS.to_string(),
            platform: DEVICE_PLATFORM.to_string(),
            language: DEVICE_LANGUAGE.to_string(),
            mobile: DEVICE_MOBILE.to_string(),
        }
    }

    pub fn fresh() -> Device {
        use rand::Rng;
        let mut rng = rand::rngs::OsRng;
        let major = rng.gen_range(140..149);
        let build = rng.gen_range(0..4);
        let patch = rng.gen_range(0..6) * 17 + 41;
        let agent = format!(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{}.{}.{}.{} Safari/537.36",
            major, build, patch, rng.gen_range(60..120)
        );
        let brands = format!(
            "\"Chromium\";v=\"{}\", \"Not:A-Brand\";v=\"{}0\"",
            major,
            rng.gen_range(2..4)
        );
        Device {
            agent,
            brands,
            platform: DEVICE_PLATFORM.to_string(),
            language: DEVICE_LANGUAGE.to_string(),
            mobile: DEVICE_MOBILE.to_string(),
        }
    }
}

impl Default for Device {
    fn default() -> Self {
        Device::plain()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_device_carries_every_header() {
        let device = Device::plain();
        assert!(device.agent.contains("Mozilla"));
        assert!(device.brands.contains("Chromium"));
        assert_eq!(device.platform, "\"Windows\"");
        assert_eq!(device.mobile, "?0");
    }

    #[test]
    fn a_fresh_device_still_looks_like_chrome() {
        let device = Device::fresh();
        assert!(device.agent.contains("Chrome/"));
        assert!(device.brands.contains("Chromium"));
        assert!(device.agent.len() > 80);
    }

    #[test]
    fn the_device_round_trips_through_json() {
        let text = serde_json::to_string(&Device::fresh()).unwrap();
        let back: Device = serde_json::from_str(&text).unwrap();
        assert_eq!(back.platform, Device::plain().platform);
    }
}
