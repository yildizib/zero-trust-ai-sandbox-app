//! The recovery key: 256 random bits that open the vault when the password is forgotten.
//!
//! It is shown as 14 groups of 4 characters. The first 52 characters are the key (Crockford base32) and the
//! last 4 are a check made from the key, so a typing error is found before anything is decrypted.

use zeroize::{ZeroizeOnDrop, Zeroizing};

use crate::crypto::{self, KEY_LEN, Key};
use crate::error::VaultError;

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const KEY_CHARS: usize = 52; // 256 bits, 5 bits per character, the last one padded
const CHECK_CHARS: usize = 4;
const GROUP: usize = 4;
const CHECK_PURPOSE: &[u8] = b"ztvault/recovery-check/v1";
const SLOT_PURPOSE: &[u8] = b"ztvault/recovery-slot/v1";

/// The recovery key. It has no `Debug`, `Display`, `Clone` or serialization, and is wiped when dropped.
/// The only way to read it is `display`, which is meant for the one screen that shows it.
pub struct RecoveryKey(Key);

impl ZeroizeOnDrop for RecoveryKey {}

impl RecoveryKey {
    pub(crate) fn random() -> Result<Self, VaultError> {
        Ok(Self(Key::random()?))
    }

    /// Reads a key typed by the user. Case, dashes and spaces do not matter, and `O`, `I` and `L` are read as
    /// `0`, `1` and `1`. A wrong length, a character outside the alphabet or a failing check is
    /// `RecoveryKeyMistyped`; nothing is decrypted and no key is derived for it.
    pub fn parse(typed: &str) -> Result<Self, VaultError> {
        let mut digits = Zeroizing::new(Vec::with_capacity(KEY_CHARS + CHECK_CHARS));
        for character in typed.chars().filter(|c| !matches!(c, '-' | ' ')) {
            digits.push(digit_of(character).ok_or(VaultError::RecoveryKeyMistyped)?);
        }
        if digits.len() != KEY_CHARS + CHECK_CHARS {
            return Err(VaultError::RecoveryKeyMistyped);
        }
        let (key_digits, check_digits) = digits.split_at(KEY_CHARS);
        let mut bytes = Zeroizing::new([0u8; KEY_LEN]);
        let mut bits = 0u32;
        let mut count = 0;
        let mut at = 0;
        for digit in key_digits {
            bits = (bits << 5) | u32::from(*digit);
            count += 5;
            if count >= 8 {
                count -= 8;
                if at < KEY_LEN {
                    bytes[at] = u8::try_from((bits >> count) & 0xff).unwrap_or(0);
                    at += 1;
                }
                bits &= (1 << count) - 1;
            }
        }
        // 52 characters carry 260 bits, so the 4 bits left over must be the zero padding
        if at != KEY_LEN || bits != 0 {
            return Err(VaultError::RecoveryKeyMistyped);
        }
        if check_digits != check_of(bytes.as_slice()).as_slice() {
            return Err(VaultError::RecoveryKeyMistyped);
        }
        Key::from_slice(bytes.as_slice())
            .map(Self)
            .ok_or(VaultError::RecoveryKeyMistyped)
    }

    /// The key as text for the screen that shows it once, in groups of four.
    pub fn display(&self) -> Zeroizing<String> {
        let mut digits = Zeroizing::new(Vec::with_capacity(KEY_CHARS + CHECK_CHARS));
        let mut bits = 0u32;
        let mut count = 0;
        for byte in self.0.as_bytes() {
            bits = (bits << 8) | u32::from(*byte);
            count += 8;
            while count >= 5 {
                count -= 5;
                digits.push(u8::try_from((bits >> count) & 0x1f).unwrap_or(0));
            }
            bits &= (1 << count) - 1;
        }
        digits.push(u8::try_from((bits << (5 - count)) & 0x1f).unwrap_or(0));
        digits.extend_from_slice(&check_of(self.0.as_bytes()));
        let mut text = Zeroizing::new(String::new());
        for (index, digit) in digits.iter().enumerate() {
            if index > 0 && index % GROUP == 0 {
                text.push('-');
            }
            text.push(char::from(ALPHABET[usize::from(*digit)]));
        }
        text
    }

    /// Whether `typed` is what the key shows from the character `start` on (counting only key characters,
    /// from 0). Setup asks the user for a few characters to be sure that the key was written down.
    pub fn confirms(&self, start: usize, typed: &str) -> bool {
        let shown = self.display();
        let shown: Vec<char> = shown.chars().filter(|c| *c != '-').collect();
        let typed: Vec<char> = typed
            .chars()
            .filter(|c| !matches!(c, '-' | ' '))
            .map(|c| c.to_ascii_uppercase())
            .collect();
        !typed.is_empty()
            && start
                .checked_add(typed.len())
                .is_some_and(|end| shown.get(start..end) == Some(typed.as_slice()))
    }

    #[cfg(test)]
    pub(crate) fn raw(&self) -> [u8; KEY_LEN] {
        *self.0.as_bytes()
    }

    /// The key that wraps the master key in the recovery slot.
    pub(crate) fn slot_key(&self) -> Key {
        crypto::subkey(&self.0, SLOT_PURPOSE)
    }
}

fn digit_of(character: char) -> Option<u8> {
    let upper = character.to_ascii_uppercase();
    let upper = match upper {
        'O' => '0',
        'I' | 'L' => '1',
        other => other,
    };
    let position = ALPHABET.iter().position(|a| char::from(*a) == upper)?;
    u8::try_from(position).ok()
}

/// The 4 check digits: the first 20 bits of a digest of the key.
fn check_of(key: &[u8]) -> [u8; CHECK_CHARS] {
    let digest = crypto::digest(&[CHECK_PURPOSE, key]);
    let bits =
        (u32::from(digest[0]) << 12) | (u32::from(digest[1]) << 4) | (u32::from(digest[2]) >> 4);
    let mut digits = [0u8; CHECK_CHARS];
    for (index, digit) in digits.iter_mut().enumerate() {
        *digit = u8::try_from((bits >> (5 * (CHECK_CHARS - 1 - index))) & 0x1f).unwrap_or(0);
    }
    digits
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
#[allow(clippy::unwrap_used, clippy::expect_used)] // a failed check must stop the test
mod tests {
    use std::fmt::{Debug, Display};
    use std::marker::PhantomData;

    use super::RecoveryKey;
    use crate::error::VaultError;

    #[test]
    fn the_shown_key_has_fourteen_groups_and_reads_back() {
        let key = RecoveryKey::random().unwrap();
        let shown = key.display();
        assert_eq!(shown.len(), 14 * 4 + 13);
        assert!(shown.split('-').all(|group| group.len() == 4));
        let back = RecoveryKey::parse(&shown).unwrap();
        assert_eq!(back.0.as_bytes(), key.0.as_bytes());
    }

    #[test]
    fn typing_in_lower_case_without_dashes_or_with_look_alikes_still_reads() {
        let key = RecoveryKey::random().unwrap();
        let shown = key.display();
        let loose = shown.replace('-', " ").to_lowercase();
        assert_eq!(
            RecoveryKey::parse(&loose).unwrap().0.as_bytes(),
            key.0.as_bytes()
        );
        let alike = shown.replace('0', "O").replace('1', "l");
        assert_eq!(
            RecoveryKey::parse(&alike).unwrap().0.as_bytes(),
            key.0.as_bytes()
        );
    }

    #[test]
    fn E03_C10_every_single_typing_error_is_recognised_as_mistyped() {
        let key = RecoveryKey::random().unwrap();
        let shown = key.display();
        let characters: Vec<char> = shown.chars().collect();
        for (index, original) in characters.iter().enumerate() {
            if *original == '-' {
                continue;
            }
            for replacement in "0123456789ABCDEFGHJKMNPQRSTVWXYZ".chars() {
                if replacement == *original {
                    continue;
                }
                let mut typed = characters.clone();
                typed[index] = replacement;
                let typed: String = typed.into_iter().collect();
                assert!(
                    matches!(
                        RecoveryKey::parse(&typed),
                        Err(VaultError::RecoveryKeyMistyped)
                    ),
                    "a change of character {index} to {replacement} was not recognised"
                );
            }
        }
    }

    #[test]
    fn E03_C10_a_missing_extra_or_unknown_character_is_mistyped() {
        let key = RecoveryKey::random().unwrap();
        let shown = key.display();
        for typed in [
            shown[1..].to_string(),
            format!("{}A", shown.as_str()),
            shown
                .replace('-', "")
                .replace(shown.chars().next().unwrap(), "U"),
            String::new(),
            "not a key".to_string(),
        ] {
            assert!(matches!(
                RecoveryKey::parse(&typed),
                Err(VaultError::RecoveryKeyMistyped)
            ));
        }
    }

    #[test]
    fn setup_can_confirm_that_a_few_characters_were_written_down() {
        let key = RecoveryKey::random().unwrap();
        let shown = key.display();
        let plain: String = shown.chars().filter(|c| *c != '-').collect();
        assert!(key.confirms(8, &plain[8..12]));
        assert!(key.confirms(0, &plain[0..4].to_lowercase()));
        let mut wrong = plain[8..12].to_string();
        wrong.replace_range(0..1, if wrong.starts_with('A') { "B" } else { "A" });
        assert!(!key.confirms(8, &wrong));
        assert!(!key.confirms(8, ""));
        assert!(!key.confirms(usize::MAX, "A"));
    }

    // A type has a trait when the inherent constant below applies; otherwise the blanket one is used.
    struct Has<T>(PhantomData<T>);
    trait Not {
        const DEBUG: bool = false;
        const DISPLAY: bool = false;
        const CLONE: bool = false;
    }
    impl<T> Not for Has<T> {}
    impl<T: Debug> Has<T> {
        const DEBUG: bool = true;
    }
    impl<T: Display> Has<T> {
        const DISPLAY: bool = true;
    }
    impl<T: Clone> Has<T> {
        const CLONE: bool = true;
    }

    #[test]
    fn E03_C12_the_recovery_key_cannot_be_printed_or_copied() {
        const { assert!(!Has::<RecoveryKey>::DEBUG) };
        const { assert!(!Has::<RecoveryKey>::DISPLAY) };
        const { assert!(!Has::<RecoveryKey>::CLONE) };
        // the check itself works: a type that has the traits is seen
        const { assert!(Has::<String>::DEBUG && Has::<String>::DISPLAY && Has::<String>::CLONE) };
    }
}
