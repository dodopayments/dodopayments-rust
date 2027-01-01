/// `url` without the password that it can contain. This does not parse the URL, because one that is
/// not valid can contain a password too.
pub(crate) fn hide_password(url: &str) -> String {
    let start = url.find("://").map_or(0, |index| index + 3);
    let (scheme, rest) = url.split_at(start);
    let parts = rest
        .rsplit_once('@')
        .and_then(|(login, host)| Some((login.split_once(':')?.0, host)));
    match parts {
        Some((user, host)) => format!("{scheme}{user}:[REDACTED]@{host}"),
        None => url.to_string(),
    }
}
