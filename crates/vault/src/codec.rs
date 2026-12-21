//! The byte layout of the vault file: fixed-size fields and length-prefixed blobs, all big-endian.

use crate::error::VaultError;

/// Builds a byte string.
#[derive(Default)]
pub(crate) struct Writer(Vec<u8>);

impl Writer {
    pub(crate) fn u8(&mut self, value: u8) -> &mut Self {
        self.0.push(value);
        self
    }

    pub(crate) fn u16(&mut self, value: u16) -> &mut Self {
        self.0.extend_from_slice(&value.to_be_bytes());
        self
    }

    pub(crate) fn u64(&mut self, value: u64) -> &mut Self {
        self.fixed(&value.to_be_bytes())
    }

    pub(crate) fn u32(&mut self, value: u32) -> &mut Self {
        self.0.extend_from_slice(&value.to_be_bytes());
        self
    }

    /// Bytes whose length the reader knows.
    pub(crate) fn fixed(&mut self, bytes: &[u8]) -> &mut Self {
        self.0.extend_from_slice(bytes);
        self
    }

    /// Bytes with a 32-bit length in front.
    pub(crate) fn blob(&mut self, bytes: &[u8]) -> Result<&mut Self, VaultError> {
        let length = u32::try_from(bytes.len()).map_err(|_| VaultError::TooLarge)?;
        self.u32(length);
        Ok(self.fixed(bytes))
    }

    pub(crate) fn finish(self) -> Vec<u8> {
        self.0
    }
}

/// Reads a byte string; any shortage is a damaged file.
pub(crate) struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }

    pub(crate) fn position(&self) -> usize {
        self.at
    }

    pub(crate) fn is_done(&self) -> bool {
        self.at == self.data.len()
    }

    pub(crate) fn fixed(&mut self, length: usize) -> Result<&'a [u8], VaultError> {
        let end = self.at.checked_add(length).ok_or(VaultError::Damaged)?;
        let bytes = self.data.get(self.at..end).ok_or(VaultError::Damaged)?;
        self.at = end;
        Ok(bytes)
    }

    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], VaultError> {
        self.fixed(N)?.try_into().map_err(|_| VaultError::Damaged)
    }

    pub(crate) fn u8(&mut self) -> Result<u8, VaultError> {
        Ok(self.array::<1>()?[0])
    }

    pub(crate) fn u16(&mut self) -> Result<u16, VaultError> {
        Ok(u16::from_be_bytes(self.array()?))
    }

    pub(crate) fn u64(&mut self) -> Result<u64, VaultError> {
        Ok(u64::from_be_bytes(self.array()?))
    }

    pub(crate) fn u32(&mut self) -> Result<u32, VaultError> {
        Ok(u32::from_be_bytes(self.array()?))
    }

    pub(crate) fn blob(&mut self) -> Result<&'a [u8], VaultError> {
        let length = usize::try_from(self.u32()?).map_err(|_| VaultError::Damaged)?;
        self.fixed(length)
    }
}

#[cfg(test)]
mod tests {
    use super::{Reader, Writer};
    use crate::error::VaultError;

    #[test]
    fn what_is_written_is_read_back() {
        let mut writer = Writer::default();
        writer.u8(7).u16(513).u32(70_000).fixed(b"ab");
        writer.blob(b"hello").unwrap();
        let bytes = writer.finish();
        let mut reader = Reader::new(&bytes);
        assert_eq!(reader.u8().unwrap(), 7);
        assert_eq!(reader.u16().unwrap(), 513);
        assert_eq!(reader.u32().unwrap(), 70_000);
        assert_eq!(reader.fixed(2).unwrap(), b"ab");
        assert_eq!(reader.blob().unwrap(), b"hello");
        assert!(reader.is_done());
    }

    #[test]
    fn a_read_past_the_end_is_a_damaged_file() {
        let mut reader = Reader::new(&[0, 0, 0, 9, 1]);
        assert!(matches!(reader.blob(), Err(VaultError::Damaged)));
        let mut reader = Reader::new(&[1]);
        assert!(matches!(reader.u16(), Err(VaultError::Damaged)));
    }
}
