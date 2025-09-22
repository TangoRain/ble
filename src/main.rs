use bluer::adv::{Advertisement, AdvertisementType};
use bluer::Session;
use std::collections::BTreeMap;

#[tokio::main(flavor = "current_thread")]
async fn main() -> bluer::Result<()> {
    // Подключаемся к BlueZ через D-Bus
    let session = Session::new().await?;
    let adapter = session.default_adapter().await?;

    println!(
        "Используется адаптер {} ({})",
        adapter.name().await?,
        adapter.address().await?
    );

    // Включаем адаптер (если он выключен)
    adapter.set_powered(true).await?;

    // Формируем данные рекламы: поместим "Hello, world!" в manufacturer data (ID 0xFFFF — тестовый)
    let mut mfg = BTreeMap::new();
    mfg.insert(0xFFFF, b"Hello, world!".to_vec());

    // Реклама в режиме Peripheral, с локальным именем устройства
    let adv = Advertisement {
        advertisement_type: AdvertisementType::Peripheral,
        local_name: Some("Pi BLE Hello".to_string()),
        discoverable: Some(true),
        manufacturer_data: mfg,
        ..Default::default()
    };

    // Запускаем рекламу. Пока handle жив — реклама идёт.
    let _handle = adapter.advertise(adv).await?;
    println!("🔵 Реклама запущена. Нажмите Ctrl+C для остановки.");

    // Ждем Ctrl+C
    let _ = tokio::signal::ctrl_c().await;
    println!("Остановка рекламы...");
    Ok(())
}
