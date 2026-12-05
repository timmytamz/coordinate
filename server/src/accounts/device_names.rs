pub const UNKNOWN_DEVICE: &str = "Unknown device";

const BROWSERS: [(&str, &str); 6] = [
    ("Edg/", "Edge"),
    ("CriOS/", "Chrome"),
    ("FxiOS/", "Firefox"),
    ("Firefox/", "Firefox"),
    ("Chrome/", "Chrome"),
    ("Safari/", "Safari"),
];
const SYSTEMS: [(&str, &str); 6] = [
    ("iPhone", "iPhone"),
    ("iPad", "iPad"),
    ("Android", "Android"),
    ("Windows", "Windows"),
    ("Macintosh", "Mac"),
    ("Linux", "Linux"),
];

fn first_known(user_agent: &str, known: &[(&str, &'static str)]) -> Option<&'static str> {
    known
        .iter()
        .find(|(marker, _)| user_agent.contains(marker))
        .map(|(_, name)| *name)
}

pub fn device_name(user_agent: Option<&str>) -> String {
    let Some(user_agent) = user_agent else {
        return UNKNOWN_DEVICE.into();
    };
    match (
        first_known(user_agent, &BROWSERS),
        first_known(user_agent, &SYSTEMS),
    ) {
        (Some(browser), Some(system)) => format!("{browser} on {system}"),
        _ => UNKNOWN_DEVICE.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IPHONE_SAFARI: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1";
    const WINDOWS_CHROME: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    const MAC_FIREFOX: &str =
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 14.7; rv:133.0) Gecko/20100101 Firefox/133.0";
    const ANDROID_CHROME: &str = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";
    const WINDOWS_EDGE: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0";
    const IPAD_CHROME: &str = "Mozilla/5.0 (iPad; CPU OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/131.0.6778.73 Mobile/15E148 Safari/604.1";

    #[test]
    fn names_common_phones_and_computers_in_plain_words() {
        let names: Vec<String> = [
            IPHONE_SAFARI,
            WINDOWS_CHROME,
            MAC_FIREFOX,
            ANDROID_CHROME,
            WINDOWS_EDGE,
            IPAD_CHROME,
        ]
        .into_iter()
        .map(|agent| device_name(Some(agent)))
        .collect();

        assert_eq!(
            names,
            [
                "Safari on iPhone",
                "Chrome on Windows",
                "Firefox on Mac",
                "Chrome on Android",
                "Edge on Windows",
                "Chrome on iPad"
            ]
        );
    }

    #[test]
    fn calls_a_missing_or_strange_browser_an_unknown_device() {
        assert_eq!(
            (device_name(None), device_name(Some("curl/8.5"))),
            (UNKNOWN_DEVICE.to_string(), UNKNOWN_DEVICE.to_string())
        );
    }
}
