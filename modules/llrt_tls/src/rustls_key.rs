// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use rustls::pki_types::PrivateKeyDer;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

#[cfg(not(feature = "encrypted-keys"))]
pub(crate) fn decrypt_private_key(
    _pem: &[u8],
    _passphrase: Option<&[u8]>,
) -> Result<PrivateKeyDer<'static>, BoxError> {
    Err(crate::client_auth::ENCRYPTED_KEY.into())
}

#[cfg(feature = "encrypted-keys")]
pub(crate) fn decrypt_private_key(
    pem: &[u8],
    passphrase: Option<&[u8]>,
) -> Result<PrivateKeyDer<'static>, BoxError> {
    use pkcs8::der::{ErrorKind, SecretDocument};
    use pkcs8::{pkcs5, EncryptedPrivateKeyInfoRef, PrivateKeyInfoRef};

    use crate::error::{BAD_DECRYPT, DECODER_UNSUPPORTED, INTERRUPTED_OR_CANCELLED};

    const BEGIN: &[u8] = b"-----BEGIN ENCRYPTED PRIVATE KEY-----";
    const END: &[u8] = b"-----END ENCRYPTED PRIVATE KEY-----";
    const UNSUPPORTED: &str = "Invalid key: unsupported key encryption";

    // No passphrase is an empty one, and OpenSSL reads at most 1024 bytes
    let passphrase = passphrase.unwrap_or_default();
    if passphrase.len() > 1024 {
        return Err(INTERRUPTED_OR_CANCELLED.into());
    }
    let find = |pem: &[u8], marker: &[u8]| pem.windows(marker.len()).position(|w| w == marker);
    let Some(start) = find(pem, BEGIN) else {
        return Err(UNSUPPORTED.into());
    };
    let end = find(&pem[start..], END).map_or(pem.len(), |end| start + end + END.len());
    let decrypt = || -> pkcs8::Result<SecretDocument> {
        let pem = std::str::from_utf8(&pem[start..end]).map_err(pkcs8::der::Error::from)?;
        let (_, der) = SecretDocument::from_pem(pem)?;
        let key = EncryptedPrivateKeyInfoRef::try_from(der.as_bytes())?.decrypt(passphrase)?;
        PrivateKeyInfoRef::try_from(key.as_bytes())?;
        Ok(key)
    };
    let key = decrypt().map_err(|e| -> BoxError {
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const PASSPHRASE: &[u8] = "pässphrase".as_bytes();

    fn read(name: &str) -> Vec<u8> {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../libs/llrt_test_tls/data");
        std::fs::read(data.join(name)).unwrap()
    }

    fn error(name: &str, passphrase: Option<&[u8]>) -> BoxError {
        decrypt_private_key(&read(name), passphrase).unwrap_err()
    }

    #[cfg(not(feature = "encrypted-keys"))]
    #[test]
    fn encrypted_keys_are_not_supported() {
        let e = error("client-encrypted.key", Some(PASSPHRASE));
        assert_eq!(
            e.to_string(),
            "Invalid key: encrypted keys are not supported"
        );
    }

    #[cfg(feature = "encrypted-keys")]
    mod encrypted_keys {
        use rustls::pki_types::pem::PemObject;

        use super::*;
        use crate::error::{BAD_DECRYPT, DECODER_UNSUPPORTED, INTERRUPTED_OR_CANCELLED};
        use crate::TlsError;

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
                assert_eq!(e.to_string(), "Invalid key: unsupported key encryption");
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
}
