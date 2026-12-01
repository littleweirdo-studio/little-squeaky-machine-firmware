use embedded_storage::{ReadStorage, Storage};
use esp_storage::{FlashStorage, FlashStorageError};
use esp_sync::NonReentrantMutex;

pub type FlashBus = NonReentrantMutex<FlashStorage<'static>>;

#[derive(Clone, Copy)]
pub struct SharedFlash(pub &'static FlashBus);

impl ReadStorage for SharedFlash {
    type Error = FlashStorageError;

    fn read(&mut self, offset: u32, bytes: &mut [u8]) -> Result<(), Self::Error> {
        self.0.with(|storage| storage.read(offset, bytes))
    }

    fn capacity(&self) -> usize {
        self.0.with(|storage| storage.capacity())
    }
}

impl Storage for SharedFlash {
    fn write(&mut self, offset: u32, bytes: &[u8]) -> Result<(), Self::Error> {
        self.0.with(|storage| storage.write(offset, bytes))
    }
}
