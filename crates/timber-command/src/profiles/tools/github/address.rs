//! Which installation's address anyone can open, judged by its host alone:
//! no server is asked, since an address may not answer until its first
//! deploy is done (a-forge-shows-a-deploy-only-where-anyone-can-open-it).

use std::net::{Ipv4Addr, Ipv6Addr};

use url::{Host, Url};

/// The ends of a name that no public name has.
const PRIVATE: [&str; 5] = ["localhost", "local", "internal", "test", "home.arpa"];

/// Whether the host of `address` is public: a name of more than one label
/// that ends in none of [`PRIVATE`], or an IP address in a public range.
pub(super) fn anyone_can_open(address: &str) -> bool {
    let Ok(url) = Url::parse(address) else {
        return false;
    };
    match url.host() {
        Some(Host::Domain(name)) => public_name(name),
        Some(Host::Ipv4(ip)) => public_v4(ip),
        Some(Host::Ipv6(ip)) => public_v6(ip),
        None => false,
    }
}

fn public_name(name: &str) -> bool {
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    let ends_in = |end: &&str| {
        name.strip_suffix(*end)
            .is_some_and(|before| before.is_empty() || before.ends_with('.'))
    };
    name.contains('.') && !PRIVATE.iter().any(ends_in)
}

/// Outside each range that IANA's registry of special IPv4 addresses says
/// is not globally reachable.
fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    let special = a == 0
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_documentation()
        || ip.is_multicast()
        || (a, b & 0b1100_0000) == (100, 64)
        || (a, b, c) == (192, 0, 0)
        || (a, b & 0b1111_1110) == (198, 18)
        || a >= 240;
    !special
}

/// In the one range that public IPv6 addresses are given from, and not of
/// documentation; an IPv4 address written as one is judged as itself.
fn public_v6(ip: Ipv6Addr) -> bool {
    if let Some(ip) = ip.to_ipv4_mapped() {
        return public_v4(ip);
    }
    let [first, second, ..] = ip.segments();
    let documentation = (first, second) == (0x2001, 0x0db8) || (first, second >> 12) == (0x3fff, 0);
    first & 0xe000 == 0x2000 && !documentation
}
