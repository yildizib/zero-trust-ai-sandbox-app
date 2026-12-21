//! Published test vectors for the cryptography libraries chosen in ADR 0005.
//! Every vector is copied from the RFC or draft named next to it.
#![allow(non_snake_case)] // criterion IDs in test names
#![allow(clippy::unwrap_used, clippy::expect_used)] // a failed check must stop the test

use argon2::{Algorithm, Argon2, AssociatedData, ParamsBuilder, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use ed25519_dalek::{Signer, SigningKey, Verifier};
use hex_literal::hex;
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

/// draft-irtf-cfrg-xchacha-03, A.3.1.
const XCHACHA_KEY: [u8; 32] =
    hex!("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f");
const XCHACHA_NONCE: [u8; 24] = hex!("404142434445464748494a4b4c4d4e4f5051525354555657");
const XCHACHA_AAD: [u8; 12] = hex!("50515253c0c1c2c3c4c5c6c7");
const XCHACHA_PLAINTEXT: &[u8] = &hex!(
    "4c616469657320616e642047656e746c656d656e206f662074686520636c6173"
    "73206f66202739393a204966204920636f756c64206f6666657220796f75206f"
    "6e6c79206f6e652074697020666f7220746865206675747572652c2073756e73"
    "637265656e20776f756c642062652069742e"
);
const XCHACHA_SEALED: &[u8] = &hex!(
    "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb"
    "731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b452"
    "2f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff9"
    "21f9664c97637da9768812f615c68b13b52e"
    "c0875924c1c7987947deafd8780acf49"
);

#[test]
fn E03_C1_xchacha20_poly1305_seals_the_published_vector() {
    let cipher = XChaCha20Poly1305::new(&XCHACHA_KEY.into());
    let sealed = cipher
        .encrypt(
            &XNonce::from(XCHACHA_NONCE),
            Payload {
                msg: XCHACHA_PLAINTEXT,
                aad: &XCHACHA_AAD,
            },
        )
        .unwrap();
    assert_eq!(sealed, XCHACHA_SEALED);
}

#[test]
fn E03_C1_xchacha20_poly1305_opens_the_published_vector() {
    let cipher = XChaCha20Poly1305::new(&XCHACHA_KEY.into());
    let opened = cipher
        .decrypt(
            &XNonce::from(XCHACHA_NONCE),
            Payload {
                msg: XCHACHA_SEALED,
                aad: &XCHACHA_AAD,
            },
        )
        .unwrap();
    assert_eq!(opened, XCHACHA_PLAINTEXT);
}

#[test]
fn E03_C1_xchacha20_poly1305_refuses_a_changed_record_or_context() {
    let cipher = XChaCha20Poly1305::new(&XCHACHA_KEY.into());
    let nonce = &XNonce::from(XCHACHA_NONCE);
    let mut changed = XCHACHA_SEALED.to_vec();
    changed[0] ^= 1;
    assert!(
        cipher
            .decrypt(
                nonce,
                Payload {
                    msg: &changed,
                    aad: &XCHACHA_AAD
                }
            )
            .is_err()
    );
    // the bound context (record id, kind, project) must match, so records cannot be swapped
    assert!(
        cipher
            .decrypt(
                nonce,
                Payload {
                    msg: XCHACHA_SEALED,
                    aad: b"another record"
                }
            )
            .is_err()
    );
}

/// RFC 9106, 5.3: Argon2id with a secret and associated data.
#[test]
fn E03_C1_argon2id_gives_the_published_tag() {
    let data = [4u8; 12];
    let mut builder = ParamsBuilder::new();
    builder.m_cost(32).t_cost(3).p_cost(4).output_len(32);
    builder.data(AssociatedData::new(&data).unwrap());
    let params = builder.build().unwrap();
    let argon =
        Argon2::new_with_secret(&[3u8; 8], Algorithm::Argon2id, Version::V0x13, params).unwrap();
    let mut tag = [0u8; 32];
    argon
        .hash_password_into(&[1u8; 32], &[2u8; 16], &mut tag)
        .unwrap();
    assert_eq!(
        tag,
        hex!("0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659")
    );
}

/// RFC 5869, A.1.
#[test]
fn E03_C1_hkdf_sha256_gives_the_published_keys() {
    let ikm = [0x0bu8; 22];
    let salt = hex!("000102030405060708090a0b0c");
    let info = hex!("f0f1f2f3f4f5f6f7f8f9");
    let (prk, hkdf) = Hkdf::<Sha256>::extract(Some(&salt), &ikm);
    assert_eq!(
        prk.as_slice(),
        hex!("077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5")
    );
    let mut okm = [0u8; 42];
    hkdf.expand(&info, &mut okm).unwrap();
    assert_eq!(
        okm,
        hex!(
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf"
            "34007208d5b887185865"
        )
    );
}

/// RFC 4231, 4.2 (HMAC-SHA-256), used for the fingerprints of design decision K132.
#[test]
fn E03_C1_hmac_sha256_gives_the_published_tag() {
    let mut mac = Hmac::<Sha256>::new_from_slice(&[0x0bu8; 20]).unwrap();
    mac.update(b"Hi There");
    assert_eq!(
        mac.finalize().into_bytes().as_slice(),
        hex!("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7")
    );
}

/// FIPS 180-2, B.1: SHA-256 of "abc".
#[test]
fn E03_C1_sha256_gives_the_published_digest() {
    assert_eq!(
        Sha256::digest(b"abc").as_slice(),
        hex!("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    );
}

/// RFC 8032, 7.1, TEST 1 (empty message).
#[test]
fn E03_C1_ed25519_signs_the_published_vector() {
    let key = SigningKey::from_bytes(&hex!(
        "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60"
    ));
    assert_eq!(
        key.verifying_key().to_bytes(),
        hex!("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
    );
    let signature = key.sign(b"");
    assert_eq!(
        signature.to_bytes(),
        hex!(
            "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155"
            "5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
        )
    );
    assert!(key.verifying_key().verify(b"", &signature).is_ok());
    assert!(key.verifying_key().verify(b"x", &signature).is_err());
}
