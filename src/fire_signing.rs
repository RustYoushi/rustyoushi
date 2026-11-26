// API request format adapted from the Apache-2.0 licensed Keiyoushi MangaFire source.
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use std::{fmt::Write, sync::LazyLock};
use url::Url;

struct Stage {
    table: Vec<u8>,
    key: Vec<u8>,
    iv: u8,
}

static STAGES: LazyLock<[Stage; 3]> = LazyLock::new(|| {
    [
        Stage {
            table: STANDARD.decode("yINlmUNho8VYJT+ibTIP+9ESiULpVEtMOoD6U6lRE0R/xwXo/Xp9NrUgC4cw/Lmo33vUyjUE40kUoEWIr/fxfNNcq2s79ShQ5NhNrFnJ4hXPwOu/SuXzIbuTQKGFvfm08E9jvCfqAtoDqvQq3dVWPQFmJjgvkISBeXY3BgANR+yVnjGbcxZ47d6kLNfZPIayTq3/YGySb1KuVZodWp/WGNAO5pfMcpaK53Hhs0allBszaMaxuouOwdxbwgxIw6YunSsXjI05Yi0j9j4eHKfSXR8Ifo/Od+8iamRfCXTyvm7NGRGYdcQ0ywcK/u6RXhrbcCm4t2eCtrDgQVecJGkQ+A==").unwrap(),
            key: STANDARD.decode("0Ec58JOY3uBzJK9m3zqIOpdlF7UFiax9DmA=").unwrap(),
            iv: 0x5a,
        },
        Stage {
            table: STANDARD.decode("IUFltCxD3Oc2cwCgkJffthaOg9cgPUb0LgW6H/VtfcF0kc5F25t+aWj6JH9VOhOaY0rAFdUxlDnl5BLNvwEJvQtP5qcw7vdb/K+chnbwnspSHT8mz5lqwz41TezG0hkO06FTjJZhsyNuFLDpD2ZZxQj/QIRcF90zpmQ7Byu483WsQqUE0C342HL+JXngRB6fRzxRyVTaKu83h7UYTJ0QMt6ixFh6S3F8gqkKwrGTL3jHNBsD45UnifK8+RGtishQV2K3rujLKEkiZxpr2dYcudFW4oFsDKhad3CLBvuyTqsCo4B7mL5IKQ1vXo/MOOvq1I1d8ar9X6Ttu5KF4fZgiA==").unwrap(),
            key: STANDARD.decode("AAdjb1iPY8CiDmq9H34tKTBF8a3oDQ==").unwrap(),
            iv: 0x35,
        },
        Stage {
            table: STANDARD.decode("NQHlu1/wVO5EmkwQymF810qqY2xG1k2obcas4Z9mCsPEIFl9pRIjFxbJ7ybMHbBckT5Ton85E0FOeHezbh/mjlEYpmpnlXOS8dgrqeq2KfxImTh1YK9y0PeMNhzA1OQzSY9brYOJq/l2QnE/hwOeZIhPixVSKIUlDb5vLcH6RWKxkIEMuP0bDwIqQ71AJJaEaMJL7A6YtyIwoRT+L5v4aZzodN/0+3nOGsfblFjgxSfPzVDjNFeNl5P26+kEC/8AHgdrpAbt3hHz3HrRN1Y6e+JHgF7ncFWnoF0y3THL1S71WgWGCa6KtSzTCCG58n68nTyj2T3Sshk7utqCtMi/ZQ==").unwrap(),
            key: STANDARD.decode("DELOJgPsVaCcblDtTGMdHzM=").unwrap(),
            iv: 0xba,
        },
    ]
});

pub(super) fn sign(mut url: Url) -> Url {
    let mut params: Vec<_> = url.query_pairs().into_owned().collect();
    params.sort_by(|first, second| first.0.cmp(&second.0));

    let mut message = url.path().trim_start_matches("/api").to_owned();
    let mut last_key = "";
    let mut index = 0;
    for (position, (key, value)) in params.iter().enumerate() {
        message.push(if position == 0 { '?' } else { '&' });
        if let Some(prefix) = key.strip_suffix("[]") {
            if last_key != key {
                index = 0;
                last_key = key;
            }
            write!(message, "{prefix}[{index}]={value}").unwrap();
            index += 1;
        } else {
            write!(message, "{key}={value}").unwrap();
        }
    }

    let mut data = message.into_bytes();
    for stage in STAGES.iter() {
        let mut previous = stage.iv;
        for (byte, key) in data.iter_mut().zip(stage.key.iter().cycle()) {
            previous = stage.table[usize::from(*byte ^ key ^ previous)];
            *byte = previous;
        }
    }

    url.query_pairs_mut()
        .clear()
        .extend_pairs(params)
        .append_pair("vrf", &URL_SAFE_NO_PAD.encode(data));
    url
}
