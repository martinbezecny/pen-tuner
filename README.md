<p align="center">
  <a href="#cesky"><b>Pro češtinu klikni zde</b></a>
</p>

<p align="center">
  <img src="packaging/pen-tuner.png" width="128" height="128" alt="Pen Tuner icon: a talking pen in front of an orange cogwheel">
</p>

<h1 align="center">Pen Tuner</h1>

<p align="center">
  <b>Make the Albi talking pen easier to use for children who need it.</b>
</p>

<p align="center">
  Some children press the volume buttons by accident. Others tap a new picture<br>
  and cut off the story that is playing. Pen Tuner lets you turn these things off.<br>
  Tick what you want to change, click one button, and the pen updates itself.
</p>

<p align="center">
  <img alt="Version 1.0.0" src="https://img.shields.io/badge/version-1.0.0-0b5d63?style=flat-square">
  <img alt="Runs on Windows and Linux" src="https://img.shields.io/badge/runs%20on-Windows%20%C2%B7%20Linux-0b5d63?style=flat-square">
  <img alt="In English and Czech" src="https://img.shields.io/badge/language-English%20%C2%B7%20%C4%8Ce%C5%A1tina-0b5d63?style=flat-square">
  <a href="LICENSE"><img alt="Free and open source, licence MPL 2.0" src="https://img.shields.io/badge/free%20%26%20open%20source-MPL%202.0-0b5d63?style=flat-square"></a>
</p>

<p align="center">
  <a href="https://github.com/martinbezecny/pen-tuner/releases/download/v1.0.0/Pen_Tuner.exe"><img src="docs/images/download-windows.svg" alt="Download for Windows" height="74"></a>
  &nbsp;
  <a href="https://github.com/martinbezecny/pen-tuner/releases/download/v1.0.0/Pen_Tuner-x86_64.AppImage"><img src="docs/images/download-linux.svg" alt="Download for Linux" height="74"></a>
</p>

<p align="center">
  <img src="docs/images/settings-en.png" alt="The Pen Tuner window. On the left is a list of tick boxes, such as Turn off the plus button and One recording at a time. On the right are pictures of the two pens, a list of 4 selected changes, and the button Install on the pen." width="100%">
  <br><sub><b>The whole app.</b> Tick the changes on the left, choose your pen on the right, and install.</sub>
</p>

> [!WARNING]
> **Please read this before you start.** Pen Tuner replaces the software inside the pen. If the pen loses power during the update, it can stop working. A changed pen can also lose its warranty. You use Pen Tuner at your own risk.

<p align="center">
  <a href="#what-you-can-change">What you can change</a> ·
  <a href="#which-pen-do-you-have">Which pen do you have?</a> ·
  <a href="#how-to-use-it">How to use it</a> ·
  <a href="#questions-and-answers">Questions and answers</a> ·
  <a href="#about-the-project">About the project</a>
</p>

## What you can change

Nothing is selected at the start. Choose only what helps your child.

| | You can |
|---|---|
| **Buttons** | Turn off plus, minus, repeat, or the music button, each one separately. Stop the child from turning the pen off; it still turns itself off when nobody uses it. Turn off Bluetooth pairing (pen 2.0). |
| **Listening** | Play one recording at a time. A tap on another picture no longer cuts off the recording. You can allow a new tap after a number of seconds, which is useful for long stories. Turn off the quizzes in books. |
| **Loudness** | Set how loud the pen is when it turns on. Lock the loudness, so that it always stays the same. |
| **Sounds** | Remove the goodbye sound, and the reminder that plays when nobody uses the pen. |

## Which pen do you have?

<table>
<tr>
<td width="50%" align="center" valign="top">
  <img src="crates/gui/ui/pen-2.0.svg" alt="Drawing of pen 2.0: a white pen in the shape of a pencil with a blue stripe near the top" height="260">
  <p><b>Pen 2.0</b><br>It looks like a pencil.<br>The socket for the cable is USB-C.</p>
</td>
<td width="50%" align="center" valign="top">
  <img src="crates/gui/ui/pen-1.0.svg" alt="Drawing of pen 1.0: a white pen with a smiling face and two round blue buttons, in its stand" height="260">
  <p><b>Pen 1.0</b><br>It has a smiling face.<br>The socket for the cable is micro USB.</p>
</td>
</tr>
</table>

**If you have pen 1.0, check its age first.** Look at the serial number on the back. If the part after the dash starts with 8, 9, A, B, or C, you can use Pen Tuner.

Do not use Pen Tuner with pens made from 2014 to 2017, or with Slovak pens.

## How to use it

1. **Download Pen Tuner** with one of the buttons above, and open the downloaded file. You do not install anything on the computer.
2. **Charge the pen**, then connect it to the computer with its USB cable.
3. **Choose your pen** and tick the changes that you want.
4. Click **Install on the pen** and wait until the app tells you to unplug it.
5. **Unplug the pen and turn it on.** The pen says that an update is in progress. Wait about 25 seconds, and do not turn the pen off.
6. **Connect the pen again.** Pen Tuner checks that the update is finished.

The app shows you each step:

<table>
<tr>
<td width="50%" valign="top"><img src="docs/images/copied-en.png" alt="The window after the copy, with the title Now unplug the pen and turn it on, and three steps" width="100%"><p align="center"><sub><b>During the update.</b> The current step has a frame.</sub></p></td>
<td width="50%" valign="top"><img src="docs/images/done-en.png" alt="The window after the update, with the title The pen is ready" width="100%"><p align="center"><sub><b>Finished.</b> Unplug the pen and try it with a book.</sub></p></td>
</tr>
</table>

### If the app does not open

- **Windows** may show "Windows protected your PC", because the app has no paid certificate. Click **More info**, then **Run anyway**.
- **Linux** may ask for permission. Right-click the file, open **Properties**, and allow it to run as a program. In a terminal, use `chmod +x Pen_Tuner-x86_64.AppImage`.

## Questions and answers

**Can I go back to the original?**<br>
Yes. Connect the pen and click **Put the original pen software back**. Then unplug the pen and turn it on, as in the steps above.

**Will I lose my books?**<br>
Pen Tuner does not delete or change the books. It adds one update file, and the pen removes that file after the update.

**Can I change the settings later?**<br>
Yes, as often as you like. Select the new settings and install again. The app remembers your last selection on this computer. It cannot read the settings from the pen.

**Do I need the internet?**<br>
Only for the first installation. Pen Tuner then downloads the original pen software from Albi's website. It does not send any information about you or your child.

**The app does not see my pen.**<br>
Use the cable that came with the pen. Some cables only charge and cannot copy files. Try another USB socket too.

**The pen did not announce an update.**<br>
Charge the pen, unplug it, and turn it on again. If this does not help, connect it and install again.

**Something else is wrong.**<br>
[Describe the problem here](https://github.com/martinbezecny/pen-tuner/issues). Write which pen you have and what you selected.

## About the project

Pen Tuner is a free, private project. Albi did not make it and does not support it.

It builds on what other people found out about the pen: [jindroush/albituzka](https://github.com/jindroush/albituzka) and [tuzilj1/albi-tuzka-patch](https://github.com/tuzilj1/albi-tuzka-patch). The window uses [Slint](https://slint.dev). The licence is the [Mozilla Public License 2.0](LICENSE).

<details>
<summary><b>For developers</b></summary>

<br>

Pen Tuner is written in Rust and needs Rust 1.92 or later.

```sh
cargo run --release -p pen-tuner    # start the app
cargo test --workspace              # run the tests
packaging/build.sh                  # build the AppImage and the exe in dist/
```

`packaging/build.sh` needs `appimagetool`, `cargo-zigbuild` with Zig, the Rust target `x86_64-pc-windows-gnu`, and MinGW.

| Folder | Content |
|---|---|
| `crates/core` | Downloads and checks the original software, applies the settings, copies the file to the pen |
| `crates/gui` | The window, in English and Czech |
| `crates/cli` | Builds a changed file without the window; it never writes to a pen |

This repository does not contain Albi's software. The app downloads it from Albi and checks its SHA-256. The tests that need it are skipped if it is missing. To run them, put the two original files at `firmware/pen-2.0/updatea.chp` and `firmware/pen-1.0/updatea.chp`. The download addresses are in `crates/core/pens/`.

To try the app without a pen, set `PEN_TUNER_TEST_FOLDER` to an empty folder. The app then uses this folder as the pen.

</details>

<br>

---

<h1 align="center" id="cesky">Pen Tuner česky</h1>

<p align="center">
  <b>Upraví mluvící tužku Albi pro děti, které to potřebují.</b>
</p>

<p align="center">
  Některé děti omylem mačkají tlačítka hlasitosti. Jiné ťuknou na další obrázek<br>
  a utnou tím příběh, který právě hraje. V Pen Tuneru můžete takové věci vypnout.<br>
  Zaškrtnete, co chcete změnit, kliknete na jedno tlačítko a tužka se aktualizuje.
</p>

<p align="center">
  <a href="https://github.com/martinbezecny/pen-tuner/releases/download/v1.0.0/Pen_Tuner.exe"><img src="docs/images/stahnout-windows.svg" alt="Stáhnout pro Windows" height="74"></a>
  &nbsp;
  <a href="https://github.com/martinbezecny/pen-tuner/releases/download/v1.0.0/Pen_Tuner-x86_64.AppImage"><img src="docs/images/stahnout-linux.svg" alt="Stáhnout pro Linux" height="74"></a>
</p>

<p align="center">
  <img src="docs/images/settings-cs.png" alt="Okno programu Pen Tuner. Vlevo je seznam zaškrtávacích políček, například Vypnout tlačítko plus a Vždy jen jedna nahrávka. Vpravo jsou obrázky obou tužek, seznam 4 vybraných změn a tlačítko Nahrát do tužky." width="100%">
  <br><sub><b>Celý program.</b> Vlevo zaškrtnete změny, vpravo vyberete svou tužku a změny nahrajete.</sub>
</p>

> [!WARNING]
> **Než začnete, přečtěte si toto.** Pen Tuner mění software uvnitř tužky. Pokud tužce během aktualizace dojde energie, může přestat fungovat. Upravená tužka může také ztratit záruku. Pen Tuner používáte na vlastní riziko.

<p align="center">
  <a href="#cs-zmeny">Co můžete změnit</a> ·
  <a href="#cs-tuzka">Kterou tužku máte?</a> ·
  <a href="#cs-postup">Jak na to</a> ·
  <a href="#cs-otazky">Otázky a odpovědi</a> ·
  <a href="#cs-projekt">O projektu</a>
</p>

<h2 id="cs-zmeny">Co můžete změnit</h2>

Na začátku není vybráno nic. Zvolte jen to, co vašemu dítěti pomůže.

| | Můžete |
|---|---|
| **Tlačítka** | Vypnout plus, minus, opakování nebo přehrávání hudby, každé zvlášť. Zabránit tomu, aby dítě tužku vypnulo; nepoužívaná tužka se dál vypíná sama. Vypnout párování Bluetooth (tužka 2.0). |
| **Poslech** | Přehrávat vždy jen jednu nahrávku. Ťuknutí na jiný obrázek ji už nepřeruší. Další ťuknutí můžete povolit po určitém počtu sekund, což se hodí u dlouhých příběhů. Vypnout kvízy v knihách. |
| **Hlasitost** | Nastavit, jak nahlas tužka hraje po zapnutí. Uzamknout hlasitost, aby byla pořád stejná. |
| **Zvuky** | Odstranit zvuk na rozloučenou a připomínku, která se ozve, když tužku nikdo nepoužívá. |

<h2 id="cs-tuzka">Kterou tužku máte?</h2>

<table>
<tr>
<td width="50%" align="center" valign="top">
  <img src="crates/gui/ui/pen-2.0.svg" alt="Kresba tužky 2.0: bílá tužka ve tvaru tužky na psaní s modrým pruhem nahoře" height="260">
  <p><b>Tužka 2.0</b><br>Vypadá jako tužka na psaní.<br>Má konektor USB-C.</p>
</td>
<td width="50%" align="center" valign="top">
  <img src="crates/gui/ui/pen-1.0.svg" alt="Kresba tužky 1.0: bílá tužka s usměvavým obličejem a dvěma kulatými modrými tlačítky ve stojánku" height="260">
  <p><b>Tužka 1.0</b><br>Má usměvavý obličej.<br>Má konektor micro USB.</p>
</td>
</tr>
</table>

**Pokud máte tužku 1.0, zjistěte nejdřív její stáří.** Podívejte se na výrobní číslo na zadní straně. Pokud část za pomlčkou začíná číslicí 8 nebo 9 nebo písmenem A, B nebo C, můžete Pen Tuner použít.

Nepoužívejte Pen Tuner s tužkami z let 2014 až 2017 ani se slovenskými tužkami.

<h2 id="cs-postup">Jak na to</h2>

1. **Stáhněte Pen Tuner** jedním z tlačítek výše a stažený soubor otevřete. Do počítače se nic neinstaluje.
2. **Nabijte tužku** a připojte ji k počítači jejím kabelem USB.
3. **Vyberte svou tužku** a zaškrtněte změny, které chcete.
4. Klikněte na **Nahrát do tužky** a počkejte, až vás program vyzve k odpojení.
5. **Odpojte tužku a zapněte ji.** Tužka ohlásí, že probíhá aktualizace. Počkejte asi 25 sekund a tužku nevypínejte.
6. **Tužku znovu připojte.** Pen Tuner zkontroluje, že aktualizace proběhla.

Program vás provede každým krokem:

<table>
<tr>
<td width="50%" valign="top"><img src="docs/images/copied-cs.png" alt="Okno po zkopírování s nadpisem Teď tužku odpojte a zapněte a se třemi kroky" width="100%"><p align="center"><sub><b>Během aktualizace.</b> Aktuální krok je v rámečku.</sub></p></td>
<td width="50%" valign="top"><img src="docs/images/done-cs.png" alt="Okno po aktualizaci s nadpisem Tužka je připravená" width="100%"><p align="center"><sub><b>Hotovo.</b> Odpojte tužku a vyzkoušejte ji s knihou.</sub></p></td>
</tr>
</table>

### Když se program neotevře

- **Windows** mohou zobrazit hlášení, že systém ochránil váš počítač, protože program nemá placený certifikát. Klikněte na **Další informace** a potom na **Přesto spustit**.
- **Linux** může chtít povolení. Klikněte na soubor pravým tlačítkem, otevřete **Vlastnosti** a povolte spouštění souboru jako programu. V terminálu použijte `chmod +x Pen_Tuner-x86_64.AppImage`.

<h2 id="cs-otazky">Otázky a odpovědi</h2>

**Dá se vrátit původní stav?**<br>
Ano. Připojte tužku a klikněte na **Vrátit původní software tužky**. Pak tužku odpojte a zapněte jako v postupu výše.

**Nepřijdu o knihy?**<br>
Pen Tuner knihy nemaže ani nemění. Přidá jeden aktualizační soubor a tužka ho po aktualizaci sama odstraní.

**Můžu nastavení později změnit?**<br>
Ano, kolikrát chcete. Vyberte nové nastavení a nahrajte ho znovu. Program si na tomto počítači pamatuje váš poslední výběr. Přečíst nastavení z tužky neumí.

**Potřebuji internet?**<br>
Jen při prvním nahrávání. Pen Tuner si tehdy stáhne původní software tužky z webu Albi. O vás ani o vašem dítěti nic neodesílá.

**Program tužku nevidí.**<br>
Použijte kabel, který byl u tužky v balení. Některé kabely umí jen nabíjet a soubory nepřenesou. Zkuste i jiný konektor USB na počítači.

**Tužka neohlásila aktualizaci.**<br>
Nabijte tužku, odpojte ji a znovu ji zapněte. Pokud to nepomůže, připojte ji a nahrajte změny ještě jednou.

**Nefunguje něco jiného.**<br>
[Popište problém tady](https://github.com/martinbezecny/pen-tuner/issues). Napište, kterou tužku máte a co jste vybrali. Můžete psát česky.

<h2 id="cs-projekt">O projektu</h2>

Pen Tuner je bezplatný soukromý projekt. Albi ho nevytvořilo a neposkytuje k němu podporu.

Vychází z toho, co o tužce zjistili jiní: [jindroush/albituzka](https://github.com/jindroush/albituzka) a [tuzilj1/albi-tuzka-patch](https://github.com/tuzilj1/albi-tuzka-patch). Okno programu používá [Slint](https://slint.dev). Licence je [Mozilla Public License 2.0](LICENSE).

<p align="center"><a href="#pen-tuner">Back to English</a></p>
