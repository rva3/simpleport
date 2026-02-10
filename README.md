# simpleport

Convient traits for the `serialport` crate (and `no_std` too).

## Implementing for `no_std`:
```rust
use simpleport::{SimpleRead, SimpleWrite};

struct USB {
    /// Let's say this is `u32 recv(void* buf, u32 size, u32 timeout)`
    recv: unsafe extern "C" fn(*mut u8, u32, u32) -> u32,
    /// ...and this is `void send(void* const buf, u32 size)` from the C layer of the firmware.
    send: unsafe extern "C" fn(*const u8, u32),
}

impl SimpleRead for USB {
    type Error = ();

    fn read(&mut self, buf: &mut [u8]) -> Result<(), Self::Error> {
        unsafe { (self.recv)(buf.as_mut_ptr(), buf.len() as u32, 0) };
        Ok(())
    }
}

impl SimpleWrite for USB {
    type Error = ();

    fn write(&mut self, buf: &[u8]) -> Result<(), Self::Error> {
        unsafe { (self.send)(buf.as_ptr(), buf.len() as u32) };
        Ok(())
    }
}
```


## License
[GLWTPL](./LICENSE)
