# Zapiski — propozycja

Robocza nazwa. Apka do łapania zadań i notatek w pracy. Windows 11 (firmowy, bez admina) i Linux, później Android. Każda instalacja ma własne dane, bez synchronizacji.

Makiety: `propozycje/index.html` (otwórz w przeglądarce; okienko szybkiego zapisu działa naprawdę, łącznie z rozpoznawaniem dat).

## Problem, który rozwiązujemy

Raz chcesz dopisać zadanie do listy, a raz udokumentować, jak coś zrobiłeś. Dotychczasowe narzędzia są albo listą zadań (Todoist, MS To Do), albo edytorem dokumentów (Obsidian, Notion). Za każdym razem trzeba było wybrać narzędzie i miejsce, zanim cokolwiek zapisałeś.

Tutaj jest jedno pole do zapisywania, a typ wybierasz jednym klawiszem:

- **Zadanie**: jedna linijka, opcjonalny termin pisany normalnie („jutro 10:00”, „pt”, „15.11”). Enter zapisuje.
- **Notatka**: tytuł i treść (Markdown), na dłuższe rzeczy typu „jak skonfigurowałem X”. Ctrl+Enter zapisuje.
- `Tab` przełącza między nimi. Nic więcej nie trzeba wybierać: bez projektów, folderów i priorytetów.

## Zasady projektowe

1. Zapis w < 3 s, z dowolnego miejsca w systemie (globalny skrót `Ctrl+Space`).
2. Zero wymaganych decyzji przy zapisie. Porządkowanie jest opcjonalne i odbywa się później.
3. Wyszukiwanie (`Ctrl+K`) zastępuje strukturę.
4. Wszystko da się zrobić klawiaturą, ale nic nie wymaga skrótów.
5. Wygląd jak natywna, spokojna aplikacja systemowa: bez gradientów, emoji, animacji dla ozdoby i „inteligentnych” funkcji. W kodzie żadnych zbędnych abstrakcji, każdy plik ma być czytelny.

## Stack

| Warstwa | Wybór |
|---|---|
| Aplikacja desktop / mobile | **Tauri 2** (Rust) |
| UI | **Svelte 5** (runes) + TypeScript + Vite |
| Dane | **SQLite** (plik lokalny), eksport do Markdown |
| Mapa myśli | Svelte Flow (`@xyflow/svelte`, MIT) |
| Parser dat PL | własny, ~100 linii, z testami |

### Windows firmowy bez admina

- Win11 ma wbudowany WebView2, więc Tauri niczego dodatkowo nie instaluje.
- Instalator NSIS w trybie `installMode: "currentUser"` instaluje się do `%LOCALAPPDATA%` bez uprawnień admina. Można też dać sam plik `.exe` (portable).
- **Ryzyko:** firmowe polityki (AppLocker, Smart App Control, SmartScreen) mogą blokować niepodpisane `.exe` uruchamiane z katalogu użytkownika. **Pierwszy krok** to zbudować pusty „hello world” i sprawdzić, czy da się go uruchomić na firmowym laptopie, zanim zainwestujemy w resztę.
- Dane w `%APPDATA%\zapiski\zapiski.db`, czyli też bez admina.

## Do decyzji (patrz makiety)

1. ~~**Układ główny**~~ **Wybrany: A „Dziennik”** (11.11.2026) — jeden strumień na dzień, zadania na górze.
2. **Mapa myśli:** wolna tablica czy drzewo. Rekomendacja: **drzewo** z automatycznym układem (Enter = obok, Tab = poniżej), bo nie wymaga ręcznego układania. Mapa wchodzi dopiero w v0.2.
3. Nazwa apki.

## Plan

- **v0.0:** pusty build Tauri, test uruchomienia na firmowym Windowsie.
- **v0.1 (napisane 11.11.2026, czeka na test):** okienko szybkiego zapisu + parser dat, Dziennik, Nadchodzące, Bez terminu, notatki (zwykły tekst, Markdown później), wyszukiwarka, ikona w trayu, autostart.
- **v0.2:** mapy myśli.
- **v0.3:** Android.
