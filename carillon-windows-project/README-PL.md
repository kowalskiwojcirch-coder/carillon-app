# Carillon 1.0 — projekt Windows

## Własna próbka
1. Otwórz folder `public`.
2. Skopiuj tam swoją próbkę i nazwij ją dokładnie `sample.wav`.
3. Wgraj cały projekt do GitHub i uruchom workflow budujący Windows.

Aplikacja ładuje tę próbkę po kliknięciu **GRAJ** i pokazuje pasek postępu. Nie ma funkcji wgrywania próbki z poziomu programu.

## MIDI
Po uruchomieniu instrumentu przejdź do Ustawienia → Połącz / odśwież MIDI. Klawiatura ekranowa zaczyna się od środkowego C4 (MIDI 60). Wszystkie numery nut MIDI są mapowane chromatycznie względem próbki C3 (MIDI 48), więc kontroler może grać nutami z całego zakresu MIDI. Web MIDI może nie być dostępne w WebView Tauri na każdym komputerze; w takim przypadku konieczna będzie natywna integracja MIDI.

## Nagrywanie
Po puszczeniu klawisza dźwięk próbki wybrzmiewa do naturalnego końca; puszczenie klawisza nie ucina próbki. Początkowa cisza krótsza niż 120 ms jest automatycznie usuwana, aby zmniejszyć odczuwalne opóźnienie. Nagrywanie przechwytuje wyjście audio silnika Carillon (bez mikrofonu). Nagrania są tymczasowe i przechowywane w pamięci bieżącej sesji.

## Budowanie
`npm install`, `npm run tauri:build`


## Discord Rich Presence (C++)

Projekt zawiera natywny most C++ oparty na oficjalnym Discord Social SDK (`src-tauri/cpp/discord_presence.cpp`). W Ustawieniach kliknij „Połącz Discord”. Application ID `1503790559805046967` jest już wpisane na stałe. Kod ustawia: Playing, „Wirtualny Carillon”, „Wersja 1.1” oraz aktualny czas rozpoczęcia.

**Ważne — wymagane przygotowanie SDK:** Discord nie dostarcza `discordpp.h` ani bibliotek DLL przez npm. Zaloguj się do [Discord Developer Portal](https://discord.com/developers/applications), utwórz aplikację, otwórz sekcję Discord Social SDK i pobierz oficjalny pakiet C++. Wypakuj jego zawartość do `src-tauri/discord_social_sdk/`, tak aby istniały dokładnie:
- `include/discordpp.h` i `include/cdiscord.h`
- `lib/release/discord_partner_sdk.lib`
- `bin/release/discord_partner_sdk.dll`

Następnie przebuduj aplikację. Bez tych plików Carillon nadal się buduje, ale przycisk Discord poinformuje, że SDK nie jest zainstalowany. Nie commituj SDK do publicznego GitHuba, jeśli naruszałoby to warunki dystrybucji Discord. Zgodnie z dokumentacją DLL `discord_partner_sdk.dll` musi być dostępna obok pliku wykonywalnego aplikacji. Skopiuj ją do katalogu wynikowego i dołącz do instalatora zgodnie z zasadami pakietowania Tauri.

Dokumentacja: [Discord Social SDK — C++](https://github.com/discord/discord-api-docs/blob/main/developers/discord-social-sdk/getting-started/using-c%2B%2B.mdx) oraz [Rich Presence](https://discord.com/developers/docs/social-sdk/classdiscordpp_1_1Client.html).
