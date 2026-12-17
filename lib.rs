#[cfg(carillon_discord_sdk)]
unsafe extern "C" {
    fn carillon_discord_start(application_id: u64) -> bool;
    fn carillon_discord_stop();
}

#[tauri::command]
fn discord_presence_start() -> Result<String, String> {
    // Carillon Discord Application ID
    const APPLICATION_ID: u64 = 1503790559805046967;
    let id = APPLICATION_ID;
    #[cfg(carillon_discord_sdk)]
    unsafe {
        if carillon_discord_start(id) {
            return Ok("Discord Rich Presence zostało uruchomione.".into());
        }
        return Err("Nie udało się uruchomić Discord Rich Presence.".into());
    }
    #[cfg(not(carillon_discord_sdk))]
    {
        let _ = id;
        Err("Brakuje Discord Social SDK. Pobierz SDK z Discord Developer Portal i umieść je w src-tauri/discord_social_sdk, zgodnie z README-PL.md.".into())
    }
}

#[tauri::command]
fn discord_presence_stop() {
    #[cfg(carillon_discord_sdk)]
    unsafe { carillon_discord_stop(); }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![discord_presence_start, discord_presence_stop])
        .run(tauri::generate_context!())
        .expect("Błąd uruchamiania aplikacji Carillon");
}
