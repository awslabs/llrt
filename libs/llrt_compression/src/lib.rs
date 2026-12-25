// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0

pub mod streaming;

#[cfg(any(feature = "zstd-c", feature = "zstd-rust"))]
pub mod zstd {
    use std::io::{BufReader, Read, Result};

    use zstd::stream::read::{Decoder as ZstdDecoder, Encoder as ZstdEncoder};
    pub use zstd::DEFAULT_COMPRESSION_LEVEL;

    pub fn encoder<R: Read>(r: R, level: i32) -> Result<ZstdEncoder<'static, BufReader<R>>> {
        ZstdEncoder::new(r, level)
    }

    pub fn decoder<R: Read>(r: R) -> Result<ZstdDecoder<'static, BufReader<R>>> {
        ZstdDecoder::new(r)
    }
}

#[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
pub mod deflate {
    use std::io::Read;

    use flate2::read::{DeflateDecoder, DeflateEncoder};
    pub use flate2::Compression;

    pub fn encoder<R: Read>(r: R, level: Compression) -> DeflateEncoder<R> {
        DeflateEncoder::new(r, level)
    }

    pub fn decoder<R: Read>(r: R) -> DeflateDecoder<R> {
        DeflateDecoder::new(r)
    }
}

#[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
pub mod gz {
    use std::io::{BufRead, Read, Result};

    pub use flate2::Compression;
    use flate2::{bufread, read::GzEncoder};

    pub fn encoder<R: Read>(r: R, level: Compression) -> GzEncoder<R> {
        GzEncoder::new(r, level)
    }

    pub fn decoder<R: BufRead>(r: R) -> GzDecoder<R> {
        GzDecoder(Some(bufread::GzDecoder::new(r)))
    }

    /// Decodes all members of the gzip data. Like in Node.js, a zero byte after a member is padding
    /// and ends the data.
    pub struct GzDecoder<R>(Option<bufread::GzDecoder<R>>);

    impl<R: BufRead> Read for GzDecoder<R> {
        fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
            while let Some(member) = &mut self.0 {
                let len = member.read(buf)?;
                if len > 0 || buf.is_empty() {
                    return Ok(len);
                }
                let has_next = matches!(member.get_mut().fill_buf()?.first(), Some(1..));
                self.0 = self
                    .0
                    .take()
                    .filter(|_| has_next)
                    .map(|member| bufread::GzDecoder::new(member.into_inner()));
            }
            Ok(0)
        }
    }
}

#[cfg(any(feature = "flate2-c", feature = "flate2-rust"))]
pub mod zlib {
    use std::io::Read;

    use flate2::read::{ZlibDecoder, ZlibEncoder};
    pub use flate2::Compression;

    pub fn encoder<R: Read>(r: R, level: Compression) -> ZlibEncoder<R> {
        ZlibEncoder::new(r, level)
    }

    pub fn decoder<R: Read>(r: R) -> ZlibDecoder<R> {
        ZlibDecoder::new(r)
    }
}

#[cfg(feature = "brotli-c")]
pub mod brotli {
    use std::io::BufRead;

    use brotlic::{CompressorReader as BrotliEncoder, DecompressorReader as BrotliDecoder};

    pub fn encoder<R: BufRead>(r: R) -> BrotliEncoder<R> {
        BrotliEncoder::new(r)
    }

    pub fn decoder<R: BufRead>(r: R) -> BrotliDecoder<R> {
        BrotliDecoder::new(r)
    }
}

#[cfg(all(not(feature = "brotli-c"), feature = "brotli-rust"))]
pub mod brotli {
    use std::io::Read;

    use brotli::{CompressorReader as BrotliEncoder, Decompressor as BrotliDecoder};

    pub fn encoder<R: Read>(r: R) -> BrotliEncoder<R> {
        BrotliEncoder::new(r, 8_096, 11, 22)
    }

    pub fn decoder<R: Read>(r: R) -> BrotliDecoder<R> {
        BrotliDecoder::new(r, 8_096)
    }
}
