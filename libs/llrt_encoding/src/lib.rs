// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::borrow::Cow;

use hex_simd::AsciiCase;
use rquickjs::{Coerced, Ctx, Exception, Value};

#[derive(Clone, PartialEq)]
pub enum Encoder {
    Hex,
    Base64,
    Base64Url,
    Windows1252,
    Utf8,
    Utf16le,
    Utf16be,
    Latin1,
    Ascii,
}

const ENCODING_MAP: phf::Map<&'static str, Encoder> = phf::phf_map! {
    "buffer" => Encoder::Utf8,
    "hex" => Encoder::Hex,
    "base64" => Encoder::Base64,
    "unicode-1-1-utf-8" => Encoder::Utf8,
    "unicode11utf8" => Encoder::Utf8,
    "unicode20utf8" => Encoder::Utf8,
    "utf-8" => Encoder::Utf8,
    "utf8" => Encoder::Utf8,
    "x-unicode20utf8" => Encoder::Utf8,
    "csunicode" => Encoder::Utf16le,
    "iso-10646-ucs-2" => Encoder::Utf16le,
    "ucs-2" => Encoder::Utf16le,
    "ucs2" => Encoder::Utf16le,
    "unicode" => Encoder::Utf16le,
    "unicodefeff" => Encoder::Utf16le,
    "utf-16" => Encoder::Utf16le,
    "utf-16le" => Encoder::Utf16le,
    "utf16le" => Encoder::Utf16le,
    "unicodefffe" => Encoder::Utf16be,
    "utf-16be" => Encoder::Utf16be,
    "ansi_x3.4-1968" => Encoder::Windows1252,
    "ascii" => Encoder::Windows1252,
    "cp1252" => Encoder::Windows1252,
    "cp819" => Encoder::Windows1252,
    "csisolatin1" => Encoder::Windows1252,
    "ibm819" => Encoder::Windows1252,
    "iso-8859-1" => Encoder::Windows1252,
    "iso-ir-100" => Encoder::Windows1252,
    "iso8859-1" => Encoder::Windows1252,
    "iso88591" => Encoder::Windows1252,
    "iso_8859-1" => Encoder::Windows1252,
    "iso_8859-1:1987" => Encoder::Windows1252,
    "l1" => Encoder::Windows1252,
    "latin1" => Encoder::Windows1252,
    "us-ascii" => Encoder::Windows1252,
    "windows-1252" => Encoder::Windows1252,
    "x-cp1252" => Encoder::Windows1252,
};

// Node.js Buffer encodings. This is a deliberately smaller set than the
// WHATWG label map above: labels like "iso-8859-1" and "windows-1252" are
// TextDecoder labels but are not valid Buffer encodings. Matching is
// case-insensitive with no trimming, like Node's Buffer.isEncoding.
const BUFFER_ENCODING_MAP: phf::Map<&'static str, Encoder> = phf::phf_map! {
    "buffer" => Encoder::Utf8,
    "utf8" => Encoder::Utf8,
    "utf-8" => Encoder::Utf8,
    "utf16le" => Encoder::Utf16le,
    "utf-16le" => Encoder::Utf16le,
    "ucs2" => Encoder::Utf16le,
    "ucs-2" => Encoder::Utf16le,
    "latin1" => Encoder::Latin1,
    "binary" => Encoder::Latin1,
    "ascii" => Encoder::Ascii,
    "hex" => Encoder::Hex,
    "base64" => Encoder::Base64,
    "base64url" => Encoder::Base64Url,
};

impl Encoder {
    pub fn from_label_optional(encoding: Option<&str>) -> Result<Self, String> {
        encoding.map_or(Ok(Self::Utf8), Self::from_label)
    }

    /// The encoding set defined by the WHATWG Encoding Standard's labels
    /// (TextEncoder/TextDecoder semantics). For Node.js `Buffer` encodings
    /// use `for_buffer` instead.
    #[allow(clippy::should_implement_trait)]
    pub fn from_label(encoding: &str) -> Result<Self, String> {
        ENCODING_MAP
            .get(encoding.trim_ascii().to_ascii_lowercase().as_str())
            .cloned()
            .ok_or_else(|| ["The \"", encoding, "\" encoding is not supported"].concat())
    }

    /// The encoding set accepted by Node.js `Buffer` methods. Differs from
    /// `from_label`: Node-style "latin1"/"binary"/"ascii" map each byte to one
    /// UTF-16 code unit instead of using the windows-1252 WHATWG table, and
    /// labels such as "iso-8859-1", "windows-1252" and "utf-16be" are rejected
    /// with Node.js's `TypeError: Unknown encoding: ...`.
    pub fn for_buffer(ctx: &Ctx<'_>, encoding: &str) -> rquickjs::Result<Self> {
        Self::try_for_buffer(encoding).ok_or_else(|| unknown_encoding(ctx, encoding))
    }

    pub fn for_buffer_optional(ctx: &Ctx<'_>, encoding: Option<&str>) -> rquickjs::Result<Self> {
        encoding.map_or(Ok(Self::Utf8), |encoding| Self::for_buffer(ctx, encoding))
    }

    /// Like `for_buffer`, but returns `None` for an unknown name instead of
    /// throwing.
    pub fn try_for_buffer(encoding: &str) -> Option<Self> {
        BUFFER_ENCODING_MAP
            .get(encoding.to_ascii_lowercase().as_str())
            .cloned()
    }

    /// The `encoding` argument of `new StringDecoder()`. `undefined`, `null` and
    /// `""` mean UTF-8. Anything else must name a Buffer encoding (see
    /// `for_buffer`), or it throws Node.js's `TypeError: Unknown encoding: ...`.
    pub fn for_string_decoder<'js>(
        ctx: &Ctx<'js>,
        encoding: Option<Value<'js>>,
    ) -> rquickjs::Result<Self> {
        let Some(encoding) = encoding.filter(|value| !value.is_undefined() && !value.is_null())
        else {
            return Ok(Self::Utf8);
        };
        let Coerced(name) = encoding.get::<Coerced<String>>()?;
        if name.is_empty() {
            return Ok(Self::Utf8);
        }
        Self::for_buffer(ctx, &name)
    }

    /// The `encoding` argument of Node.js `writable.write()`. Any falsy value
    /// (`undefined`, `null`, `""`, `false`, `0`, `NaN`, ...) means UTF-8.
    /// Anything else must be a string naming a Buffer encoding (see
    /// `for_buffer`), or it throws Node.js's `TypeError: Unknown encoding: ...`.
    pub fn for_writable<'js>(
        ctx: &Ctx<'js>,
        encoding: Option<Value<'js>>,
    ) -> rquickjs::Result<Self> {
        let name = match encoding {
            Some(value) if value.get::<Coerced<bool>>()?.0 => {
                let Some(string) = value.as_string() else {
                    let Coerced(name) = value.get::<Coerced<String>>()?;
                    return Err(unknown_encoding(ctx, &name));
                };
                Some(string.to_string()?)
            },
            _ => None,
        };
        Self::for_buffer_optional(ctx, name.as_deref())
    }

    pub fn encode_to_string(&self, bytes: &[u8], lossy: bool) -> Result<String, String> {
        match self {
            Self::Hex => Ok(bytes_to_hex_string(bytes)),
            Self::Base64 => Ok(bytes_to_b64_string(bytes)),
            Self::Base64Url => Ok(bytes_to_b64_url_safe_string(bytes)),
            Self::Utf8 => bytes_to_utf8_string(bytes, lossy),
            Self::Windows1252 => Ok(bytes_to_windows1252_string(bytes)),
            Self::Utf16le => bytes_to_utf16_string(bytes, Endian::Little, lossy),
            Self::Utf16be => bytes_to_utf16_string(bytes, Endian::Big, lossy),
            Self::Latin1 => Ok(bytes_to_latin1_string(bytes)),
            Self::Ascii => Ok(bytes_to_ascii_string(bytes)),
        }
    }

    #[allow(dead_code)]
    pub fn encode(&self, bytes: &[u8]) -> Result<Vec<u8>, String> {
        match self {
            Self::Hex => Ok(bytes_to_hex(bytes)),
            Self::Base64 => Ok(bytes_to_b64(bytes)),
            Self::Base64Url => Ok(bytes_to_b64_url_safe_string(bytes).into_bytes()),
            Self::Utf8
            | Self::Windows1252
            | Self::Utf16le
            | Self::Utf16be
            | Self::Latin1
            | Self::Ascii => Ok(bytes.to_vec()),
        }
    }

    pub fn decode<'a, T: Into<Cow<'a, [u8]>>>(&self, bytes: T) -> Result<Vec<u8>, String> {
        match self {
            Self::Hex => bytes_from_hex(bytes),
            Self::Base64 | Self::Base64Url => bytes_from_b64(bytes),
            Self::Utf8
            | Self::Windows1252
            | Self::Utf16le
            | Self::Utf16be
            | Self::Latin1
            | Self::Ascii => Ok(bytes.into().into()),
        }
    }

    pub fn decode_from_string(&self, string: String) -> Result<Vec<u8>, String> {
        match self {
            Self::Hex => bytes_from_hex(string.into_bytes()),
            Self::Base64 | Self::Base64Url => bytes_from_b64(string.into_bytes()),
            Self::Utf8 | Self::Windows1252 => Ok(string.into_bytes()),
            Self::Utf16le => Ok(string
                .encode_utf16()
                .flat_map(|utf16| utf16.to_le_bytes())
                .collect::<Vec<u8>>()),
            Self::Utf16be => Ok(string
                .encode_utf16()
                .flat_map(|utf16| utf16.to_be_bytes())
                .collect::<Vec<u8>>()),
            Self::Latin1 | Self::Ascii => Ok(string
                .encode_utf16()
                .map(|utf16| (utf16 & 0xFF) as u8)
                .collect::<Vec<u8>>()),
        }
    }

    pub fn as_label(&self) -> &str {
        match self {
            Self::Hex => "hex",
            Self::Base64 => "base64",
            Self::Base64Url => "base64url",
            Self::Windows1252 => "windows-1252",
            Self::Utf8 => "utf-8",
            Self::Utf16le => "utf-16le",
            Self::Utf16be => "utf-16be",
            Self::Latin1 => "latin1",
            Self::Ascii => "ascii",
        }
    }
}

/// Node.js's `ERR_UNKNOWN_ENCODING`.
fn unknown_encoding(ctx: &Ctx<'_>, name: &str) -> rquickjs::Error {
    Exception::throw_type(ctx, &["Unknown encoding: ", name].concat())
}

pub fn bytes_to_hex(bytes: &[u8]) -> Vec<u8> {
    hex_simd::encode_type(bytes, AsciiCase::Lower)
}

pub fn bytes_from_hex<'a, T: Into<Cow<'a, [u8]>>>(hex_bytes: T) -> Result<Vec<u8>, String> {
    hex_simd::decode_to_vec(hex_bytes.into()).map_err(|err| err.to_string())
}

pub fn bytes_from_b64<'a, T: Into<Cow<'a, [u8]>>>(base64_bytes: T) -> Result<Vec<u8>, String> {
    let bytes: Cow<'a, [u8]> = base64_bytes.into();

    //need to collect since memchr2_iter is borrowing bytes. This is fine since we're unlikely to contain url safe base64
    let url_safe_byte_positions: Vec<usize> = memchr::memchr2_iter(b'-', b'_', &bytes).collect();

    if url_safe_byte_positions.is_empty() {
        return base64_simd::forgiving_decode_to_vec(&bytes).map_err(|e| e.to_string());
    }

    //doesn't allocate for already owned data
    let mut bytes = bytes.into_owned();
    for pos in url_safe_byte_positions {
        bytes[pos] = match bytes[pos] {
            b'-' => b'+',
            b'_' => b'/',
            _ => unreachable!(),
        };
    }
    base64_simd::forgiving_decode_to_vec(&bytes).map_err(|e| e.to_string())
}

// Node's "latin1"/"binary" decode maps every byte to one UTF-16 code unit.
pub fn bytes_to_latin1_string(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| char::from(byte)).collect()
}

// Node's "ascii" decode additionally unsets the high bit of each byte.
pub fn bytes_to_ascii_string(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| char::from(byte & 0x7F)).collect()
}

/// Strict standard-base64 decode (single SIMD pass): rejects url-safe chars,
/// whitespace and bad padding, matching @smithy/util-base64 semantics.
pub fn bytes_from_b64_strict(bytes: &[u8]) -> Result<Vec<u8>, String> {
    base64_simd::STANDARD
        .decode_to_vec(bytes)
        .map_err(|e| e.to_string())
}

pub fn bytes_to_b64_string(bytes: &[u8]) -> String {
    base64_simd::STANDARD.encode_to_string(bytes)
}

pub fn bytes_to_b64_url_safe_string(bytes: &[u8]) -> String {
    base64_simd::URL_SAFE_NO_PAD.encode_to_string(bytes)
}

pub fn bytes_from_b64_url_safe(bytes: &[u8]) -> Result<Vec<u8>, String> {
    base64_simd::URL_SAFE_NO_PAD
        .decode_to_vec(bytes)
        .map_err(|e| e.to_string())
}

pub fn bytes_to_b64(bytes: &[u8]) -> Vec<u8> {
    base64_simd::STANDARD.encode_type(bytes)
}

pub fn bytes_to_hex_string(bytes: &[u8]) -> String {
    hex_simd::encode_to_string(bytes, AsciiCase::Lower)
}

pub fn bytes_to_utf8_string(bytes: &[u8], lossy: bool) -> Result<String, String> {
    if lossy {
        Ok(String::from_utf8_lossy(bytes).to_string())
    } else {
        String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())
    }
}

pub fn bytes_to_windows1252_string(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| index_windows_1252(byte)).collect()
}

// https://encoding.spec.whatwg.org/index-windows-1252.txt
fn index_windows_1252(byte: u8) -> char {
    match byte {
        0x80 => '\u{20AC}',
        0x82 => '\u{201A}',
        0x83 => '\u{0192}',
        0x84 => '\u{201E}',
        0x85 => '\u{2026}',
        0x86 => '\u{2020}',
        0x87 => '\u{2021}',
        0x88 => '\u{02C6}',
        0x89 => '\u{2030}',
        0x8A => '\u{0160}',
        0x8B => '\u{2039}',
        0x8C => '\u{0152}',
        0x8E => '\u{017D}',
        0x91 => '\u{2018}',
        0x92 => '\u{2019}',
        0x93 => '\u{201C}',
        0x94 => '\u{201D}',
        0x95 => '\u{2022}',
        0x96 => '\u{2013}',
        0x97 => '\u{2014}',
        0x98 => '\u{02DC}',
        0x99 => '\u{2122}',
        0x9A => '\u{0161}',
        0x9B => '\u{203A}',
        0x9C => '\u{0153}',
        0x9E => '\u{017E}',
        0x9F => '\u{0178}',
        _ => char::from(byte),
    }
}

#[derive(Clone, Copy)]
pub enum Endian {
    Little,
    Big,
}

pub fn bytes_to_utf16_string(bytes: &[u8], endian: Endian, lossy: bool) -> Result<String, String> {
    if !lossy && !bytes.len().is_multiple_of(2) {
        return Err("Input byte slice length must be even".to_string());
    }

    let data16: Vec<u16> = match endian {
        Endian::Little => bytes
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes)
            .collect(),
        Endian::Big => bytes
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_be_bytes)
            .collect(),
    };

    let mut result = if lossy {
        String::from_utf16_lossy(&data16)
    } else {
        String::from_utf16(&data16).map_err(|e| e.to_string())?
    };

    // Odd trailing byte in lossy mode produces a replacement character
    if lossy && !bytes.len().is_multiple_of(2) {
        let last = data16.last().copied();
        if !matches!(last, Some(0xD800..=0xDBFF)) {
            result.push('\u{FFFD}');
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b64_strict_matches_smithy_semantics() {
        // canonical decodes
        assert_eq!(bytes_from_b64_strict(b"SGVsbG8=").unwrap(), b"Hello");
        // url-safe, whitespace, bad-padding are rejected (like @smithy/util-base64)
        assert!(bytes_from_b64_strict(b"-_8=").is_err());
        assert!(bytes_from_b64_strict(b"SGVs bG8=").is_err());
        assert!(bytes_from_b64_strict(b"SGVsbG8").is_err());
    }

    #[test]
    fn windows1252_decodes_special_bytes() {
        assert_eq!(bytes_to_windows1252_string(&[0x80]), "€");
        assert_eq!(bytes_to_windows1252_string(&[0x82]), "‚");
        assert_eq!(bytes_to_windows1252_string(&[0x93]), "“");
        assert_eq!(bytes_to_windows1252_string(&[0xFF]), "ÿ");
    }
}
