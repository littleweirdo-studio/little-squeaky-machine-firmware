use esp_bootloader_esp_idf::{
    ota_updater::OtaUpdater,
    partitions::{AppPartitionSubType, Error, FlashStorage, PARTITION_TABLE_MAX_LEN},
};

pub fn select_launcher(flash: &mut FlashStorage<'_>) -> Result<(), Error> {
    let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
    let mut updater = OtaUpdater::new(flash, &mut buffer)?;
    updater.reset_data()?;
    if updater.selected_partition()? != AppPartitionSubType::Factory {
        return Err(Error::InvalidState);
    }
    Ok(())
}
