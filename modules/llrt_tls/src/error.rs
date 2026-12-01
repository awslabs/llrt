// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::borrow::Cow;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsError {
    pub message: Cow<'static, str>,
    pub code: Option<Cow<'static, str>>,
    pub library: Option<&'static str>,
    pub reason: Option<&'static str>,
    pub openssl_error_stack: Vec<String>,
}

impl fmt::Display for TlsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TlsError {}

#[cfg(any(
    feature = "tls-openssl",
    all(
        feature = "encrypted-keys",
        any(feature = "tls-ring", feature = "tls-aws-lc", feature = "tls-graviola")
    )
))]
pub(crate) const INTERRUPTED_OR_CANCELLED: TlsError = TlsError {
    message: Cow::Borrowed("error:07880109:common libcrypto routines::interrupted or cancelled"),
    code: Some(Cow::Borrowed("ERR_OSSL_CRYPTO_INTERRUPTED_OR_CANCELLED")),
    library: Some("common libcrypto routines"),
    reason: Some("interrupted or cancelled"),
    openssl_error_stack: Vec::new(),
};

#[cfg(all(
    feature = "encrypted-keys",
    any(feature = "tls-ring", feature = "tls-aws-lc", feature = "tls-graviola")
))]
pub(crate) const BAD_DECRYPT: TlsError = TlsError {
    message: Cow::Borrowed("error:1C800064:Provider routines::bad decrypt"),
    code: Some(Cow::Borrowed("ERR_OSSL_BAD_DECRYPT")),
    library: Some("Provider routines"),
    reason: Some("bad decrypt"),
    openssl_error_stack: Vec::new(),
};

#[cfg(all(
    feature = "encrypted-keys",
    any(feature = "tls-ring", feature = "tls-aws-lc", feature = "tls-graviola")
))]
pub(crate) const DECODER_UNSUPPORTED: TlsError = TlsError {
    message: Cow::Borrowed("error:1E08010C:DECODER routines::unsupported"),
    code: Some(Cow::Borrowed("ERR_OSSL_UNSUPPORTED")),
    library: Some("DECODER routines"),
    reason: Some("unsupported"),
    openssl_error_stack: Vec::new(),
};
