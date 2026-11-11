# Zapiski

Zadania i notatki w jednym miejscu. Tauri 2 + Svelte 5. Założenia są w [PROPOZYCJA.md](PROPOZYCJA.md), a makiety w [propozycje/index.html](propozycje/index.html).

## Stan: v0.0, test środowiska

Aplikacja sprawdza tylko, czy na danym komputerze działa:

1. samo uruchomienie,
2. zapis do katalogu danych użytkownika,
3. globalny skrót `Ctrl+Space`.

## Linux

Jednorazowo (Ubuntu/Debian):

```bash
sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Uruchomienie w trybie deweloperskim:

```bash
pnpm install
pnpm tauri dev
```

## Windows (firmowy, bez admina)

`.exe` buduje GitHub Actions (`.github/workflows/build.yml`). Po przebiegu pobierz artefakt `zapiski-windows`. Są w nim dwa pliki:

- `zapiski.exe`: wersja przenośna, uruchamiana bez instalacji,
- `Zapiski_*_x64-setup.exe`: instalator, który instaluje tylko dla bieżącego użytkownika (`%LOCALAPPDATA%`), bez admina.

Najpierw sprawdź wersję przenośną. Jeśli Windows ją zablokuje (SmartScreen: „Więcej informacji” → „Uruchom mimo to”; AppLocker: brak takiej opcji), zapisz dokładną treść komunikatu.
