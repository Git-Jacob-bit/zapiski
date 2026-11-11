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
- Dane w `%APPDATA%\pl.zapiski.notes\zapiski.db`, czyli też bez admina.

## Decyzje

1. **Układ główny: A „Dziennik”** (wybrany 11.11.2026).
2. **Mapa myśli: drzewo** z automatycznym układem (Enter = obok, Tab = poniżej). Wybrane przeze mnie (Claude) przy pracy nocnej, bo nie wymaga ręcznego układania. Do zmiany, jeśli w praktyce będzie brakować wolnej tablicy.
3. Nazwa „Zapiski” zostaje roboczo.

## Zakres 1.0 (ustalony 11.11.2026 przy pracy nocnej)

Kryterium: apka, której da się używać na co dzień w pracy bez sięgania po inne narzędzie.

| Wersja | Co |
|---|---|
| v0.0 | test uruchomienia na firmowym Windowsie |
| v0.1 | szybki zapis (Ctrl+Space) z polskimi datami, Dziennik, Nadchodzące, Bez terminu, notatki, wyszukiwarka, zasobnik, autostart |
| v0.2 | cofanie usunięcia (zamiast „Na pewno?”), notatki w Markdown z podglądem |
| v0.3 | mapy myśli (drzewo); węzeł można zamienić w zadanie, które pojawia się w Dzienniku |
| v0.4 | ustawienia, codzienna kopia zapasowa (14 dni), eksport wszystkiego do plików Markdown, przypomnienia (powiadomienie o godzinie zadania) |
| v0.5 | własna ikona, układ na wąski ekran, Android (APK z GitHub Actions) |
| **v1.0** (napisane 12.11.2026 w nocy, czeka na test) | wydanie na GitHubie: Windows (instalator i .exe), Linux (.deb, AppImage), Android (.apk) |

Celowo poza 1.0: synchronizacja (każda instalacja osobno, tak ustaliliśmy), zadania cykliczne, wolna tablica, priorytety i projekty.
