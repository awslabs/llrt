// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use pkcs8::der::{ErrorKind, SecretDocument};
use pkcs8::{pkcs5, EncryptedPrivateKeyInfoRef, PrivateKeyInfoRef};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};

use crate::error::{BAD_DECRYPT, DECODER_UNSUPPORTED, INTERRUPTED_OR_CANCELLED};

type BoxError = Box<dyn std::error::Error + Send + Sync>;

pub(crate) fn decrypt_private_key(
    pem: &[u8],
    passphrase: Option<&[u8]>,
) -> Result<PrivateKeyDer<'static>, BoxError> {
    const BEGIN: &[u8] = b"-----BEGIN ENCRYPTED PRIVATE KEY-----";
    const UNSUPPORTED: &str = "Invalid key: unsupported encryption algorithm";

    // No passphrase is an empty one, and OpenSSL reads at most 1024 bytes
    let passphrase = passphrase.unwrap_or_default();
    if passphrase.len() > 1024 {
        return Err(INTERRUPTED_OR_CANCELLED.into());
    }
    let Some(start) = pem.windows(BEGIN.len()).position(|w| w == BEGIN) else {
        return Err(UNSUPPORTED.into());
    };
    // rustls's PEM reader skips ENCRYPTED PRIVATE KEY blocks; relabel a copy as PRIVATE KEY
    let pem =
        String::from_utf8_lossy(&pem[start..]).replacen("ENCRYPTED PRIVATE KEY", "PRIVATE KEY", 2);
    let der =
        PrivatePkcs8KeyDer::from_pem_slice(pem.as_bytes()).map_err(|_| DECODER_UNSUPPORTED)?;
    let key = decrypt(der.secret_pkcs8_der(), passphrase).map_err(|e| -> BoxError {
        match e {
            pkcs8::Error::EncryptedPrivateKey(pkcs5::Error::DecryptFailed) => BAD_DECRYPT.into(),
            pkcs8::Error::EncryptedPrivateKey(
                pkcs5::Error::UnsupportedAlgorithm { .. } | pkcs5::Error::NoPbes1CryptSupport,
            ) => UNSUPPORTED.into(),
            pkcs8::Error::Asn1(e) if matches!(e.kind(), ErrorKind::OidUnknown { .. }) => {
                UNSUPPORTED.into()
            },
            _ => DECODER_UNSUPPORTED.into(),
        }
    })?;
    Ok(PrivateKeyDer::Pkcs8(key.as_bytes().to_vec().into()))
}

fn decrypt(der: &[u8], passphrase: &[u8]) -> pkcs8::Result<SecretDocument> {
    let key = EncryptedPrivateKeyInfoRef::try_from(der)?.decrypt(passphrase)?;
    PrivateKeyInfoRef::try_from(key.as_bytes())?;
    Ok(key)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::TlsError;

    const PASSPHRASE: &[u8] = "pässphrase".as_bytes();

    fn read(name: &str) -> Vec<u8> {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../libs/llrt_test_tls/data");
        std::fs::read(data.join(name)).unwrap()
    }

    fn error(name: &str, passphrase: Option<&[u8]>) -> BoxError {
        decrypt_private_key(&read(name), passphrase).unwrap_err()
    }

    fn tls_error(e: BoxError) -> TlsError {
        *e.downcast::<TlsError>().unwrap()
    }

    #[test]
    fn decrypts_encrypted_keys() {
        for (encrypted, plain) in [
            ("client-encrypted.key", "client.key"),
            ("ec-encrypted-hmac-sha1.key", "ec.key"),
            ("ec-encrypted-scrypt.key", "ec.key"),
        ] {
            let key = decrypt_private_key(&read(encrypted), Some(PASSPHRASE)).unwrap();
            let expected = PrivateKeyDer::from_pem_slice(&read(plain)).unwrap();
            assert_eq!(key, expected, "{encrypted}");
        }
    }

    #[test]
    fn wrong_passphrase() {
        for passphrase in [None, Some(&b"wrong"[..])] {
            let e = error("client-encrypted.key", passphrase);
            assert_eq!(tls_error(e), BAD_DECRYPT);
        }
        let e = error("client-encrypted.key", Some(&[b'x'; 1025]));
        assert_eq!(tls_error(e), INTERRUPTED_OR_CANCELLED);
    }

    #[test]
    fn unsupported_encryption() {
        for name in [
            "client-encrypted-traditional.key",
            "ec-encrypted-hmac-md5.key",
            "ec-encrypted-des3.key",
        ] {
            let e = error(name, Some(PASSPHRASE));
            assert_eq!(
                e.to_string(),
                "Invalid key: unsupported encryption algorithm"
            );
        }
    }

    #[test]
    fn malformed_key() {
        let pem = b"-----BEGIN ENCRYPTED PRIVATE KEY-----\n\
                    MIIBvTBXBgkqhkiG9w0BBQ0wSjApBgkqhkiG9w0BBQwwHAQI\n\
                    -----END ENCRYPTED PRIVATE KEY-----\n";
        let e = decrypt_private_key(pem, Some(PASSPHRASE)).unwrap_err();
        assert_eq!(tls_error(e), DECODER_UNSUPPORTED);
    }
}
