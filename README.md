# Zapiski

Zadania, notatki i mapy myśli w jednym miejscu. Tauri 2 + Svelte 5 + SQLite. Windows, Linux, Android.
Założenia i zakres są w [PROPOZYCJA.md](PROPOZYCJA.md), a pierwsze makiety w [propozycje/index.html](propozycje/index.html).

Gotowe paczki są w zakładce **Releases** na GitHubie (od wersji 1.0).

## Jak używać

- **`Ctrl+Space` w dowolnym programie** otwiera okienko szybkiego zapisu. Wpisujesz i dajesz Enter.
  - `Tab` przełącza między **Zadaniem** a **Notatką**.
  - W zadaniu termin piszesz normalnie: `dziś`, `jutro`, `pojutrze`, `pt` / `w piątek` / `do pt`, `za 3 dni`, `za tydzień`, `20.11`, `14:30`, `o 9`. Pod polem widać, co zostało rozpoznane.
  - W notatce pierwsza linia to tytuł, a `Ctrl+Enter` zapisuje.
  - `Esc` albo kliknięcie obok chowa okienko. Niezapisany tekst zostaje na następny raz.
- **Dziś**: zadania na dziś i zaległe, a pod nimi wszystko, co dziś zapisałeś. Strzałki u góry (albo `Alt+←/→`) przełączają na inne dni.
- **Nadchodzące**: zadania z terminem od jutra. **Bez terminu**: zadania bez daty.
- **Kliknięcie w zadanie** pozwala zmienić treść. Dopisanie terminu (np. „ jutro”) przenosi zadanie. Obok są skróty: „Na jutro”, „Bez terminu”, „Usuń”.
- **Usunięcie** da się cofnąć przez kilka sekund (przycisk „Cofnij” albo `Ctrl+Z`).
- **Notatki**: Markdown z podglądem. Kliknięcie w treść przełącza na edycję, a `Esc` z powrotem do podglądu. Checkboxy `- [ ]` da się klikać w podglądzie. `Ctrl+N` tworzy nową notatkę.
- **Mapy myśli**: drzewo, które układa się samo.
  - `Enter` dodaje węzeł obok, `Tab` pod spodem.
  - `Shift+Tab` przenosi węzeł poziom wyżej, a `Alt+↑/↓` przesuwa go w górę i w dół.
  - `Ctrl+Enter` zamienia węzeł w zadanie, które pojawia się w Dzienniku (termin dopisz w treści). Odhaczenie w jednym miejscu widać w drugim.
- **`Ctrl+K`** szuka we wszystkim. Wielkość liter i polskie znaki nie mają znaczenia.
- **Przypomnienia**: o godzinie zadania (np. „raport pt 10:00”) przychodzi powiadomienie systemowe. Można je wyłączyć w Ustawieniach.
- Zamknięcie okna chowa je do zasobnika (obok zegara), żeby `Ctrl+Space` i przypomnienia dalej działały. Wyjście z aplikacji: prawy klik na ikonę → „Zakończ”.
- **Ustawienia**:
  - uruchamianie z systemem (bez admina),
  - folder danych i kopii zapasowych,
  - eksport wszystkiego do plików Markdown.

## Dane

Wszystko jest w jednym pliku SQLite:
- Windows: `%APPDATA%\pl.zapiski.notes\zapiski.db`
- Linux: `~/.local/share/pl.zapiski.notes/zapiski.db`

Obok, w folderze `kopie`, apka robi raz dziennie kopię (`zapiski-RRRR-MM-DD.db`) i trzyma 14 ostatnich. Przywrócenie kopii:
1. Zamknij apkę (ikona w zasobniku → Zakończ).
2. Usuń `zapiski.db-wal` i `zapiski.db-shm`, jeśli leżą obok.
3. Podmień `zapiski.db` na wybraną kopię i uruchom apkę.

## Instalacja

**Windows (także firmowy, bez admina):**
- `Zapiski_*_x64-setup.exe` instaluje do `%LOCALAPPDATA%`, tylko dla bieżącego użytkownika.
- `zapiski.exe` to wersja przenośna. Powiadomienia działają pewnie tylko w wersji zainstalowanej.

Jeśli Windows zablokuje uruchomienie (SmartScreen: „Więcej informacji” → „Uruchom mimo to”; AppLocker: brak takiej opcji), zapisz dokładną treść komunikatu.

**Linux:** `sudo apt install ./Zapiski_*_amd64.deb` albo AppImage. Globalny skrót działa pod X11. Pod Waylandem okienko otworzysz z ikony w zasobniku.

**Windows z blokadą administratora (AppLocker), apka w WSL:** zainstaluj `.deb` w WSL, a na Windowsie zrób skrót (`.lnk`) do
`C:\Program Files\WSL\wslg.exe -d Ubuntu --cd ~ -- zapiski --capture` z „Klawiszem skrótu”, np. `Ctrl+Alt+Z` (Windows nie pozwala na samo `Ctrl+Space`).
Skrót działa tylko z pulpitu albo menu Start. `zapiski --capture` otwiera okienko szybkiego zapisu (gdy apka już działa, w działającej instancji).

**Android:** `zapiski.apk`. Pole zapisu jest na dole Dziennika, a nawigacja na dolnym pasku. Globalnego skrótu, zasobnika i eksportu na telefonie nie ma.

## Rozwój

```bash
pnpm install
pnpm dev          # sam interfejs w przeglądarce, na danych testowych w pamięci
pnpm tauri dev    # cała aplikacja (wymaga Rusta i bibliotek poniżej)
pnpm test         # testy parsera dat
pnpm check        # typy
cargo test -p zapiski-core --manifest-path src-tauri/Cargo.toml   # testy danych — bez bibliotek okienkowych
```

W przeglądarce okienko szybkiego zapisu jest pod `http://localhost:1420/?window=capture`.

Linux, jednorazowo (Ubuntu/Debian), żeby uruchomić `pnpm tauri dev`:

```bash
sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Struktura

| Plik | Co robi |
|---|---|
| `src-tauri/core/` | dane bez Tauri: schemat i migracje (`db.rs`), mapy (`maps.rs`), kopie (`backup.rs`), eksport (`export.rs`), z testami |
| `src-tauri/src/lib.rs` | komendy wywoływane z interfejsu |
| `src-tauri/src/background.rs` | przypomnienia i codzienna kopia |
| `src-tauri/src/desktop.rs` | zasobnik, `Ctrl+Space`, autostart, jedna instancja |
| `src/lib/dates.ts` | rozpoznawanie terminów po polsku, z testami |
| `src/lib/api.ts` | wywołania backendu, a poza Tauri atrapa z `mock.ts` |
| `src/lib/CaptureBox.svelte` | pole zapisu (okienko i dół Dziennika) |
| `src/lib/App.svelte` | nawigacja i przełączanie widoków |
| `src/lib/MapEditor.svelte` | edytor mapy myśli |
| `assets/icon.svg` | źródło ikony (`pnpm tauri icon assets/icon.svg`) |

### Wydania

Push na `main` buduje Windows, Linux i Android (artefakty w przebiegu Actions). Tag `v*` dodatkowo tworzy wydanie z plikami do pobrania (`docs/WYDANIE.md` to jego opis).

APK musi być podpisany zawsze tym samym kluczem, inaczej aktualizacja wymaga odinstalowania (i utraty danych). Klucz leży lokalnie w `.secrets/` (poza gitem; zrób kopię). Żeby GitHub podpisywał APK sam, ustaw raz sekrety repo:

```bash
base64 -w0 .secrets/zapiski-release.keystore | gh secret set ANDROID_KEYSTORE
gh secret set ANDROID_KEY_PASSWORD < .secrets/haslo.txt
```

Bez nich workflow zostawia `zapiski-niepodpisany.apk`.
