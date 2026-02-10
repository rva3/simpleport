# simpleport
Convenient traits for the bare-metal I/O.

## Implementing for `no_std`:
```rust
use simpleport::{SimpleRead, SimpleWrite};

enum UsbError {
    Timeout,
}

struct USB {
    /// Let's say this is `i32 recv(void* buf, u32 size, u32 timeout)`
    recv: unsafe extern "C" fn(*mut u8, u32, u32) -> i32,
    /// ...and this is `void send(void* const buf, u32 size)` from the C layer of the firmware.
    send: unsafe extern "C" fn(*const u8, u32),
}

impl SimpleRead for USB {
    type Error = UsbError;

    fn read(&mut self, buf: &mut [u8]) -> Result<(), Self::Error> {
        if unsafe { (self.recv)(buf.as_mut_ptr(), buf.len() as u32, 10_000) } == -1 {
            Err(UsbError::Timeout)
        } else {
            Ok(())
        }
    }
}

impl SimpleWrite for USB {
    type Error = UsbError;

    fn write(&mut self, buf: &[u8]) -> Result<(), Self::Error> {
        unsafe { (self.send)(buf.as_ptr(), buf.len() as u32) };
        Ok(())
    }
}
```


## License
[GLWTPL](./LICENSE)
