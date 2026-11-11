# Zapiski

Zadania i notatki w jednym miejscu. Tauri 2 + Svelte 5 + SQLite. Założenia są w [PROPOZYCJA.md](PROPOZYCJA.md), a pierwsze makiety w [propozycje/index.html](propozycje/index.html).

## Jak używać

- **`Ctrl+Space` w dowolnym programie** otwiera okienko szybkiego zapisu. Wpisujesz i dajesz Enter.
  - `Tab` przełącza między **Zadaniem** a **Notatką**.
  - W zadaniu termin piszesz normalnie: `dziś`, `jutro`, `pojutrze`, `pt` / `w piątek` / `do pt`, `za 3 dni`, `za tydzień`, `20.11`, `14:30`, `o 9`. Pod polem widać, co zostało rozpoznane.
  - W notatce pierwsza linia to tytuł, a `Ctrl+Enter` zapisuje.
  - `Esc` albo kliknięcie obok chowa okienko. Niezapisany tekst zostaje na następny raz.
- **Dziś**: zadania na dziś i zaległe, a pod nimi wszystko, co dziś zapisałeś. Strzałki u góry (albo `Alt+←/→`) przełączają na inne dni.
- **Nadchodzące**: zadania z terminem od jutra. **Bez terminu**: zadania bez daty.
- **Kliknięcie w zadanie** pozwala zmienić treść. Dopisanie terminu (np. „ jutro”) przenosi zadanie. Po najechaniu na zadanie są skróty: „Na jutro”, „Bez terminu”, „Usuń”.
- **Notatki**: lista i edytor, który zapisuje się sam. `Ctrl+N` tworzy nową notatkę.
- **`Ctrl+K`** szuka we wszystkim. Wielkość liter i polskie znaki nie mają znaczenia.
- Zamknięcie okna chowa je do zasobnika (obok zegara), żeby `Ctrl+Space` dalej działał. Wyjście z aplikacji: prawy klik na ikonę → „Zakończ”.
- Opcja „Uruchamiaj z systemem” jest na dole paska bocznego. Działa bez admina.

Dane leżą w jednym pliku SQLite:
- Windows: `%APPDATA%\pl.zapiski.notes\zapiski.db`
- Linux: `~/.local/share/pl.zapiski.notes/zapiski.db`

## Rozwój

```bash
pnpm install
pnpm dev          # sam interfejs w przeglądarce, na danych testowych w pamięci
pnpm tauri dev    # cała aplikacja (wymaga Rusta i bibliotek poniżej)
pnpm test         # testy parsera dat
pnpm check        # typy
cargo test --manifest-path src-tauri/Cargo.toml   # testy bazy
```

W przeglądarce okienko szybkiego zapisu jest pod `http://localhost:1420/?window=capture`.

Linux, jednorazowo (Ubuntu/Debian):

```bash
sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Globalny skrót na Linuksie działa pod X11. Pod Waylandem okienko otworzysz z ikony w zasobniku.

### Struktura

| Plik | Co robi |
|---|---|
| `src-tauri/src/db.rs` | tabela `entries` i wszystkie zapytania, z testami |
| `src-tauri/src/desktop.rs` | zasobnik, `Ctrl+Space`, autostart, jedna instancja |
| `src-tauri/src/lib.rs` | komendy wywoływane z interfejsu |
| `src/lib/dates.ts` | rozpoznawanie terminów po polsku, z testami |
| `src/lib/api.ts` | wywołania backendu, a poza Tauri atrapa z `mock.ts` |
| `src/lib/CaptureBox.svelte` | pole zapisu (okienko i dół Dziennika) |
| `src/lib/App.svelte` | pasek boczny i przełączanie widoków |

## Windows (firmowy, bez admina)

`.exe` buduje GitHub Actions (`.github/workflows/build.yml`) po każdym pushu na `main`. Z przebiegu pobierz artefakt `zapiski-windows`. Są w nim dwa pliki:

- `zapiski.exe`: wersja przenośna, uruchamiana bez instalacji,
- `Zapiski_*_x64-setup.exe`: instalator, który instaluje tylko dla bieżącego użytkownika (`%LOCALAPPDATA%`), bez admina.

Jeśli Windows zablokuje uruchomienie (SmartScreen: „Więcej informacji” → „Uruchom mimo to”; AppLocker: brak takiej opcji), zapisz dokładną treść komunikatu.
