const VERSION_PREFIX: char = 'v';

fn numbers_in(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version.trim_start_matches(VERSION_PREFIX).split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let bug = parts.next()?.parse().ok()?;
    parts.next().is_none().then_some((major, minor, bug))
}

pub fn is_real_version(version: &str) -> bool {
    numbers_in(version).is_some()
}

pub fn is_newer(candidate: &str, than: &str) -> bool {
    match (numbers_in(candidate), numbers_in(than)) {
        (Some(candidate), Some(than)) => candidate > than,
        _ => false,
    }
}
