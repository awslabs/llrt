// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0

use std::io::{self, Write};

#[cfg(all(not(feature = "brotli-c"), feature = "brotli-rust"))]
use brotli as brotlic;

/// Streaming decompressor that maintains state across chunks
pub enum StreamingDecoder {
    #[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
    Gzip(GzipDecoder),
    #[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
    Deflate(flate2::write::ZlibDecoder<Vec<u8>>),
    #[cfg(any(feature = "zstd-c", feature = "zstd-rust"))]
    Zstd(zstd::stream::write::Decoder<'static, Vec<u8>>),
    #[cfg(any(feature = "brotli-c", feature = "brotli-rust"))]
    Brotli(brotlic::DecompressorWriter<Vec<u8>>),
    Identity,
}

impl StreamingDecoder {
    pub fn new(encoding: &str) -> io::Result<Self> {
        match encoding {
            #[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
            "gzip" => Ok(Self::Gzip(GzipDecoder::new())),
            #[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
            "deflate" => Ok(Self::Deflate(flate2::write::ZlibDecoder::new(Vec::new()))),
            #[cfg(any(feature = "zstd-c", feature = "zstd-rust"))]
            "zstd" => Ok(Self::Zstd(zstd::stream::write::Decoder::new(Vec::new())?)),
            #[cfg(feature = "brotli-c")]
            "br" => Ok(Self::Brotli(brotlic::DecompressorWriter::new(Vec::new()))),
            #[cfg(all(not(feature = "brotli-c"), feature = "brotli-rust"))]
            "br" => Ok(Self::Brotli(brotlic::DecompressorWriter::new(
                Vec::new(),
                8_096,
            ))),
            "" | "identity" => Ok(Self::Identity),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unsupported encoding: {}", encoding),
            )),
        }
    }

    /// Decompress a chunk of data, returning the decompressed output
    pub fn decompress_chunk(&mut self, input: &[u8]) -> io::Result<Vec<u8>> {
        match self {
            Self::Identity => Ok(input.to_vec()),
            #[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
            Self::Gzip(decoder) => decoder.decompress_chunk(input),
            #[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
            Self::Deflate(decoder) => {
                decoder.write_all(input)?;
                decoder.flush()?;
                Ok(std::mem::take(decoder.get_mut()))
            },
            #[cfg(any(feature = "zstd-c", feature = "zstd-rust"))]
            Self::Zstd(decoder) => {
                decoder.write_all(input)?;
                decoder.flush()?;
                Ok(std::mem::take(decoder.get_mut()))
            },
            #[cfg(any(feature = "brotli-c", feature = "brotli-rust"))]
            Self::Brotli(decoder) => {
                decoder.write_all(input)?;
                decoder.flush()?;
                Ok(std::mem::take(decoder.get_mut()))
            },
        }
    }

    /// Finish decompression and return any remaining data
    pub fn finish(self) -> io::Result<Vec<u8>> {
        match self {
            Self::Identity => Ok(Vec::new()),
            #[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
            Self::Gzip(decoder) => decoder.member.finish(),
            #[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
            Self::Deflate(decoder) => decoder.finish(),
            #[cfg(any(feature = "zstd-c", feature = "zstd-rust"))]
            Self::Zstd(decoder) => Ok(decoder.into_inner()),
            #[cfg(feature = "brotli-c")]
            Self::Brotli(decoder) => decoder
                .into_inner()
                .map_err(|e| io::Error::other(e.to_string())),
            #[cfg(all(not(feature = "brotli-c"), feature = "brotli-rust"))]
            Self::Brotli(decoder) => decoder
                .into_inner()
                .map_err(|_| io::Error::other("brotli decompression failed")),
        }
    }
}

/// Decodes all members of a gzip stream. Like in Node.js, a zero byte after a member is padding and
/// ends the data.
#[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
pub struct GzipDecoder {
    member: flate2::write::GzDecoder<Vec<u8>>,
    is_padding: bool,
}

#[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
impl GzipDecoder {
    fn new() -> Self {
        Self {
            member: flate2::write::GzDecoder::new(Vec::new()),
            is_padding: false,
        }
    }

    fn decompress_chunk(&mut self, mut input: &[u8]) -> io::Result<Vec<u8>> {
        while !input.is_empty() && !self.is_padding {
            // Nothing is written once the member is complete
            let len = self.member.write(input)?;
            if len > 0 {
                input = &input[len..];
            } else if input[0] == 0 {
                self.is_padding = true;
            } else {
                let next = flate2::write::GzDecoder::new(Vec::new());
                let output = std::mem::replace(&mut self.member, next).finish()?;
                *self.member.get_mut() = output;
            }
        }
        self.member.flush()?;
        Ok(std::mem::take(self.member.get_mut()))
    }
}

#[cfg(all(test, any(feature = "flate2-c", feature = "flate2-rust")))]
mod tests {
    use std::io::Read;

    use super::*;

    fn gzip(data: &[u8]) -> Vec<u8> {
        let mut compressed = Vec::new();
        crate::gz::encoder(data, crate::gz::Compression::default())
            .read_to_end(&mut compressed)
            .unwrap();
        compressed
    }

    fn gunzip(input: &[u8]) -> io::Result<Vec<u8>> {
        let mut output = Vec::new();
        crate::gz::decoder(input).read_to_end(&mut output)?;
        Ok(output)
    }

    fn gunzip_chunks(input: &[u8], size: usize) -> io::Result<Vec<u8>> {
        let mut decoder = StreamingDecoder::new("gzip")?;
        let mut output = Vec::new();
        for chunk in input.chunks(size) {
            output.extend(decoder.decompress_chunk(chunk)?);
        }
        output.extend(decoder.finish()?);
        Ok(output)
    }

    #[test]
    fn test_gzip_members() {
        let members = [gzip(b"hello "), gzip(b""), gzip(b"world")].concat();
        let padded = [&members[..], &[0; 20], &gzip(b"ignored")].concat();

        for input in [members, padded] {
            assert_eq!(gunzip(&input).unwrap(), b"hello world");
            for size in 1..=input.len() {
                assert_eq!(gunzip_chunks(&input, size).unwrap(), b"hello world");
            }
        }
    }

    #[test]
    fn test_gzip_invalid_members() {
        let member = gzip(b"hello");
        let mut wrong_checksum = member.clone();
        wrong_checksum[member.len() - 8] ^= 1;

        for input in [
            [&member[..], b"garbage"].concat(),
            [&member[..], &member[..12]].concat(),
            [&wrong_checksum[..], &member].concat(),
        ] {
            assert!(gunzip(&input).is_err());
            for size in 1..=input.len() {
                assert!(gunzip_chunks(&input, size).is_err());
            }
        }
    }
}
