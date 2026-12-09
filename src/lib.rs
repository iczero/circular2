use std::io::{BufRead, Read, Write};

#[derive(Debug, Clone)]
pub struct Buffer {
    /// backing buffer
    buf: Vec<u8>,
    /// pointer to start of data
    start: usize,
    /// pointer to end of data
    end: usize,
}

impl Buffer {
    /// create buffer with given capacity
    pub fn with_capacity(capacity: usize) -> Buffer {
        let buf = vec![0; capacity];
        Buffer {
            buf,
            start: 0,
            end: 0,
        }
    }

    /// create buffer by copying slice
    pub fn from_slice(data: &[u8]) -> Buffer {
        Buffer {
            buf: data.to_owned(),
            start: 0,
            end: data.len(),
        }
    }

    /// Create buffer from backing [`Vec`].
    ///
    /// This will create an empty buffer that reuses the allocation of the
    /// provided `Vec` up to `vec.len()`. The backing `Vec` should typically
    /// have `vec.len() == vec.capacity()`.
    pub fn from_backing_vec(vec: Vec<u8>) -> Buffer {
        Buffer {
            buf: vec,
            start: 0,
            end: 0,
        }
    }

    /// Recover the backing [`Vec`] from this buffer.
    pub fn into_inner(self) -> Vec<u8> {
        self.buf
    }

    /// resize buffer to a larger size
    pub fn grow(&mut self, new_size: usize) -> bool {
        if new_size <= self.buf.len() {
            false
        } else {
            self.buf.resize(new_size, 0);
            true
        }
    }

    /// return data currently available to consume
    pub fn available_data(&self) -> usize {
        self.end - self.start
    }

    /// return available space for new data
    pub fn available_space(&self) -> usize {
        self.buf.len() - self.end
    }

    /// return capacity of backing buffer
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    /// return if buffer is empty (no data to read)
    pub fn empty(&self) -> bool {
        self.end == self.start
    }

    /// mark data as having been consumed
    pub fn consume(&mut self, count: usize) -> usize {
        if count > self.available_data() {
            panic!("attempted to consume more data than available");
        }
        self.start += count;

        if self.empty() {
            self.reset();
        }

        count
    }

    /// inform buffer that new data has been written to available space
    pub fn fill(&mut self, count: usize) -> usize {
        if count > self.available_space() {
            panic!("attempted to write more data than available space");
        }
        self.end += count;
        count
    }

    /// return pointer to start of data
    pub fn position(&self) -> usize {
        self.start
    }

    /// reset start/end pointers to beginning of backing buffer, will not modify data
    pub fn reset(&mut self) {
        self.start = 0;
        self.end = 0;
    }

    /// returns slice with data available to read
    pub fn data(&self) -> &[u8] {
        &self.buf[self.start..self.end]
    }

    /// returns slice with space available to write
    pub fn space(&mut self) -> &mut [u8] {
        &mut self.buf[self.end..]
    }

    /// move remaining data to beginning of buffer and reset position() to 0
    pub fn shift(&mut self) {
        if self.start == 0 {
            return;
        }

        let len = self.end - self.start;
        self.buf.copy_within(self.start..self.end, 0);
        self.start = 0;
        self.end = len;
    }
}

impl Read for Buffer {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let read_from = self.data();
        let read_len = read_from.len().min(buf.len());
        buf[..read_len].copy_from_slice(&read_from[..read_len]);
        self.start += read_len;

        if self.empty() {
            self.reset();
        }

        Ok(read_len)
    }
}

impl BufRead for Buffer {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        Ok(self.data())
    }

    fn consume(&mut self, amount: usize) {
        self.consume(amount);
    }
}

impl Write for Buffer {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let write_to = self.space();
        let write_len = write_to.len().min(buf.len());
        write_to[..write_len].copy_from_slice(&buf[..write_len]);
        self.end += write_len;
        Ok(write_len)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn test_write(target: &mut Buffer, buf: &[u8]) {
        assert_eq!(target.write(buf).unwrap(), buf.len());
    }

    #[test]
    fn fill_and_consume() {
        let mut b = Buffer::with_capacity(10);
        assert_eq!(b.available_data(), 0);
        assert_eq!(b.available_space(), 10);
        let res = b.write(b"abcd");
        assert!(matches!(res, Ok(4)));
        assert_eq!(b.available_data(), 4);
        assert_eq!(b.available_space(), 6);

        assert_eq!(b.data(), &b"abcd"[..]);

        b.consume(2);
        assert_eq!(b.available_data(), 2);
        assert_eq!(b.available_space(), 6);
        assert_eq!(b.data(), &b"cd"[..]);

        b.shift();
        assert_eq!(b.available_data(), 2);
        assert_eq!(b.available_space(), 8);
        assert_eq!(b.data(), &b"cd"[..]);

        assert_eq!(b.write(&b"efghijklmnop"[..]).ok(), Some(8));
        assert_eq!(b.available_data(), 10);
        assert_eq!(b.available_space(), 0);
        assert_eq!(b.data(), &b"cdefghijkl"[..]);
        b.shift();
        assert_eq!(b.available_data(), 10);
        assert_eq!(b.available_space(), 0);
        assert_eq!(b.data(), &b"cdefghijkl"[..]);
    }

    #[test]
    fn set_position() {
        let mut output = [0; 5];
        let mut b = Buffer::with_capacity(10);
        test_write(&mut b, b"abcdefgh");
        let _ = b.read(&mut output).unwrap();
        assert_eq!(b.available_data(), 3);
        assert_eq!(b.position(), 5);
    }
}
