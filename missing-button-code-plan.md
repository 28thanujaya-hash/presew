# Missing ribbon commands

18 December 2026, Asia/Colombo. Plan only. No app code was written, nothing was compiled, and the GitHub Actions runs were left alone.

Counts below are the buttons that still need a command written or an existing command extended. A button the latest ribbon commit already bound to a live command is not in the count.

| App | Buttons | How the set was taken |
|---|---|---|
| PreseW | 44 | Word controls whose 18 Dec morning audit says `no command found` (57), after commit `7843fb762` ("Add Word ribbon names for commands that already exist"). Five names sit on both Shape Format and the chart Format tab; each name is counted once. |
| PrezoP | 87 | Buttons the click report still marks not on screen, whose DeckCraft command cell is empty (98), minus the 11 that commit `292f2b16` bound to a command that already existed. |
| PreciX | 138 | Same rule against the GridCraft audit (141 with an empty command), minus Format Selection (commit `94d96804` binds `chart.formatSelection`), minus the split "Scatter (X" / "Y) or Bubble" pair counted as one button, minus PivotTable Analyze › Insert Timeline… because it is the same not-implemented `insert.timeline` as the Timeline button in the list of seven. |

Sources: `C:\Users\raiga\Downloads\Word-365-controls-PreseW.csv`, `PowerPoint-365-controls-PrezoP.csv`, `Excel-365-controls-PreciX.csv`, the three `*-button-test\REPORT.md` files, and the catalogs and command lists in `C:\Pre3\presew`, `C:\Pre3\prezop`, and `C:\Pre3\precix` (`docs/parity-checklist.md`, `crates/engine/src/catalog.rs`, `crates/engine/src/cmd`). Groups are the ones those catalogs use. Where a catalog row does not name the button, the group is the one Word, PowerPoint, or Excel puts it in, and the report's line is quoted as "docs do not name it".

## GitLab

Pulling GitLab code does not save writing any of these commands.

- [Calligra](https://invent.kde.org/office/calligra) (KDE GitLab). A file search for `mailmerge`, `screenshot`, and `DiagramReader` on master returned no files to a non-JavaScript fetch. The one concrete SmartArt hit is draft merge request [!120](https://invent.kde.org/office/calligra/-/merge_requests/120) (7 June 2024). The author says the diagram reader still crashes on some SmartArt and lays shapes out at the wrong size. That is not finished or beta code, and it is C++ against Calligra's own model, not a command these Rust apps can call.
- [Gnumeric](https://gitlab.gnome.org/GNOME/gnumeric). Public project page and issues show charts, column widths, and CSV import. They do not show sparklines, slicers, or pivot timelines. The code is C under the GPL. It does not drop into GridCraft.
- Code search on both GitLab hosts answered 401, so this is not a sweep of every repository. No other GitLab project turned up a finished or beta command for these buttons.

## Already named, not in the 44

Commit `7843fb762` put Word's name on these. They are not part of the 44.

Live, so no new command: Table Design › Borders › Border Styles, Pen Style, Pen Weight, Pen Color. All four call `table.borders`, which now takes `style`, `width`, and `color`.

Named, still not in the engine registry (`HEADLESS` in `catalog.rs` says `no`):

| Button | Tab and group | Command id already on the button | What is still missing |
|---|---|---|---|
| 3D Models | Insert › Illustrations | `insert.model3d` | The catalog says a command could insert a 3-D model file. The id is not registered. |
| Screenshot | Insert › Illustrations | `insert.screenshot` | Screen capture of other windows. Marked `os`, not registered. |
| Ink Equation | Equation › Tools (catalog also lists Insert › Symbols) | `insert.inkEquation` | Drawn with a pen or pointer. Marked `window`, not registered. |
| Online Pictures… | Header & Footer › Insert (catalog lists Insert › Illustrations) | `insert.onlinePicture` | Online image search. Marked `os`, not registered. |

## PreseW — 44

Each entry is one control name. "Extend" means the registered command can take the new case. "New" means no registered command does this.

### Home

**Dictate.** Home › Voice. The catalog row is `tools.dictate`: speech recognition, marked not live (`os`). The click report shows the button greyed out. Pending upstream note: wordcraft pull request 2046 is about local dictate models; it is not in this tree. Do not extend Read Aloud. That command speaks the document. This one would turn speech into text. New command, and only if a local recogniser is in scope. Otherwise the button should say the service is not available.

**Add-ins.** Home › Add-ins. Docs do not name this button. The catalog's nearest row is Insert › Add-ins › Get Add-ins (`addins.get`), marked not live (`os`, add-in store). `tools.templates` is "Templates and Add-ins" and is live. Extend `tools.templates` for add-ins that are already files on the machine. A store browser is a new command and needs a service this app does not have.

### Insert

**Online Videos…** Insert › Media. Docs do not name it. The catalog row is `insert.video`, marked not live (`os`, online video service). `insert.picture` inserts a local file. Do not extend it to fetch a web video. New command only with a local file picker for a video file. An online search is the same class as `insert.onlinePicture`.

**eSignature fields.** Insert › Text. Docs do not name it. No catalog id. Word inserts signature fields into the document. There is no signature-line command in the registry (GridCraft's `insert.signatureLine` is a different app and is marked not implemented). New command if a signature line is in scope. It is not an extension of content controls unless those controls already have a signature type. They are not listed under that name.

### References

**Change Provider.** References › Citations & Bibliography. Docs do not name it. `references.citationStyle` (APA, MLA, Chicago) and `references.bibliography` are live. Word's Change Provider switches the bibliography service (Word's built-in list versus a reference manager). Extend `references.citationStyle` only for choosing among the styles already stored in the file. A new provider is a new command, and the docs do not describe one.

### Mailings

**Update Labels.** Mailings › Write & Insert Fields. Docs do not name the button. `docs/ui-parity.md` and `docs/target-app-parity.md` say label sheets for every selected recipient already work (`#4880`) and that this is not Update Labels. Update Labels copies the first label's layout and formatting onto the other labels, then fills merge fields. Nearby live commands are `mailings.insertField`, `mailings.addressBlock`, `mailings.preview`, and the record buttons. Extend the label-sheet writer so one command reapplies the first label. Do not start a second mail-merge model.

### View

**Reset Window Position.** View › Window. Docs do not name it. `view.newWindow`, `view.arrangeAll`, and `view.switchWindows` are live and were named in `7843fb762`. Reset puts the window back to a normal size and position after Arrange All or a move. Extend `view.arrangeAll` with a `reset` parameter, or a small command that only restores the frame. It should not create another window.

### Help

Docs do not say what these do, and they do not put them on a ribbon tab. Word's Help tab is the group. None of them edit the document.

| Button | What it must do | Extend? |
|---|---|---|
| Help | Open the help topics. | `tools.search` searches the document and the command list. It is not a help book. New only if a local help page exists. Otherwise the button opens that search. |
| Contact Support… | Word opens a Microsoft support page. | No local command. Do not invent an account login. The button should say support is not in this app. |
| Feedback | Word sends a comment to Microsoft. | Same. No command to extend. |
| Show Training | Word opens training links. | Same. |
| What's New | Word lists features added in that build. | A short local page of the PreseW changes is a new, small command. There is no registry id for it. |
| Get Word Mobile App | Word links to the mobile app. | Not this app. No command. |

### Table Layout

**Insert Cells…** Table Layout › Rows & Columns. Docs do not name it. Live neighbours: `table.insertRowAbove`, `table.insertRowBelow`, `table.insertColumnLeft`, `table.insertColumnRight`, and `table.insertAt` ("Insert Row or Column by Clicking"). Word's dialog asks whether to shift cells right, shift cells down, insert a whole row, or insert a whole column. Extend `table.insertAt` so the dialog's four choices call the row and column commands that already exist. A new command is only needed for "shift cells" inside the row, which those four do not do.

### Picture Format

**Picture Effects.** Picture Format › Picture Styles. The audit found no command under this name. `picture.effects` is registered as "Artistic Effects" and the new ribbon uses it for Artistic Effects (`effect: blur`). Word's Picture Effects menu is shadow, reflection, glow, soft edges, bevel, and 3-D rotation. `shape.effects` is the shape menu. Extend `picture.effects` with those effect names if the picture path already stores them. Do not send a picture through `shape.effects` unless the same drawing object is used. Artistic Effects (paint, blur) stay the effect values already there.

**Picture Layout.** Picture Format › Picture Styles. Docs do not name it. Word turns the selected pictures into a SmartArt graphic. `smartArt.layout` changes a graphic that already exists. `insert` of SmartArt exists as its own command path (`docs/target-app-parity.md`, Insert › SmartArt). Extend that insert so the selected pictures become the graphic's items. A new command is the conversion step. `smartArt.layout` alone does not create the graphic.

### Shape Format and the chart Format tab

These five names are missing on both tabs. One implementation, two buttons.

**Shape Height** and **Shape Width.** Size group on both tabs. Picture Format already calls `picture.size`. `shape.size` is registered for Shape Format › Size. The chart Format tab has no size command of its own. Extend `shape.size` for a shape, and `picture.size` for a picture. For a chart, add width and height on the chart object only if `shape.size` does not already address it. Do not add a third size command if the chart is stored as a shape.

**Size and Position.** Size group on both tabs. Word opens the size dialog: height, width, rotation, scale, position. `shape.size` and `shape.rotation` are live. `view.formatShapePane` opens the format pane. Extend `view.formatShapePane` so it opens on the Size page, and keep `shape.size` and `shape.rotation` as the values that page writes. No separate command unless the pane cannot show size.

**ShapeStylesGallery.** Shape Styles on both tabs. Shape Format › Quick Styles already calls `wordArt.style`. That is a text style, not the shape-style gallery (fill, outline, and effect presets). `shape.fill`, `shape.outline`, and `shape.effects` are live. Extend those three with a `style` name that sets all three at once. The gallery is a menu of that one call. `wordArt.style` stays the text quick style.

**Format Text Effects…** WordArt Styles on both tabs. Docs do not name it. `format.textEffects` is the Home control for text effects. `wordArt.textFill` and `wordArt.textOutline` are live and are already on the chart Format tab. Extend `format.textEffects` so the dialog writes the word-art fill and outline. Do not add a second effects model.

The next ones are missing on one tab only.

**Edit Shape.** Shape Format › Insert Shapes. Docs do not name it. Word's menu is Change Shape and Edit Points. `shape.change` is registered as Change Shape. Extend `shape.change` for the shape list. Edit Points has no command. That part is new.

**Quick Styles.** Format (chart) › Shape Styles. Shape Format already calls `wordArt.style`. On a chart this gallery is chart quick styles in Word, but the button name matches the shape gallery. Use the same `style` extension as ShapeStylesGallery (`shape.fill`, `shape.outline`, `shape.effects`). Do not point a chart's shape gallery at `wordArt.style`.

**Format Object…** Format (chart) › Shape Styles. Shape Format already calls `view.formatShapePane`. Extend that same command for a chart selection. The click report's Format Object row was "no command found" because the chart Format tab did not exist yet.

**Chart Elements.** Format › Current Selection. Docs do not name it on this tab. Chart Design › Add Chart Element already calls `chart.title`, `chart.legend`, and `chart.dataLabels`. Extend that menu onto this button. No new chart model.

**Format Selection.** Format › Current Selection. `chart.axis` and `chart.series` are "Format Axis" and "Format Series". `view.formatShapePane` formats a shape. Extend `chart.axis` or `chart.series` based on what is selected, and `view.formatShapePane` when the selection is the chart's shape. One button, existing commands.

**Reset to Match Style.** Format › Current Selection. Docs do not name it. Word drops overrides and puts the selection back on the chart style. There is no chart-style command. `chart.series` sets fill, line, markers, and labels. A reset is a new small command that clears those overrides. It should call the same series writer, not a new renderer.

**Change Shape.** Format › Insert Shapes. `shape.change` is live on Shape Format. Extend it for a chart's selected shape. If the selection is a data point, this is not `shape.change`. That case is new and rare. Start with the shape case.

**Text Effects.** Format › WordArt Styles. Same as Format Text Effects: extend `format.textEffects` and the word-art fill and outline commands.

### Chart Design

**Quick Layout.** Chart Design › Chart Layouts. Docs do not name it. A quick layout is a preset of title, legend, and labels. `chart.title`, `chart.legend`, and `chart.dataLabels` are live. New command `chart.quickLayout` that only calls those three with a layout name. No new drawing code.

**Change Colors.** Chart Design › Chart Styles. Docs do not name it. `chart.series` sets a series fill. Extend `chart.series` with a palette (the same idea as PrezoP's `chart.options` `palette` field). The menu is a list of palettes.

**Switch Row/Column.** Chart Design › Data. Docs do not name it. `chart.editData` rewrites categories and series. Extend it with `swap: true` that exchanges categories and series names. Do not add a second chart store.

**Refresh Data.** Chart Design › Data. Docs do not name it. `docs/target-app-parity.md` says Edit Data rewrites the embedded workbook. Refresh, in Word, reloads a linked workbook. There is no link command. If the chart has only embedded data, this button re-runs the read that `chart.editData` already uses. A new command is needed only when an external workbook link exists. It does not today.

**ChartStylesGallery.** Chart Design › Chart Styles. Docs do not name it. Same extension as Change Colors: a `style` on `chart.series` (colors plus the layout presets from Quick Layout). One gallery, those parameters.

### SmartArt Design

The catalog lists `smartArt.items`, `smartArt.textPane`, `smartArt.addShape`, `smartArt.promote`, `smartArt.demote`, `smartArt.layout`, `smartArt.colors`, `smartArt.reset`. Docs do not name the four buttons below.

**Add Bullet.** Create Graphic. Word adds a bullet under the selected shape. `smartArt.addShape` adds a shape. `smartArt.items` edits the item list. Extend `smartArt.items` with an action that appends a child bullet. Do not overload `smartArt.addShape` if a bullet is text inside a shape rather than a new shape.

**Move Before** and **Move After.** Create Graphic. Word moves the selected shape earlier or later among its siblings. `smartArt.promote` and `smartArt.demote` change level, not order. Extend `smartArt.items` with `move: before|after`. New only if items cannot be reordered today.

**Right to Left.** Create Graphic. Word mirrors the graphic. `smartArt.layout` picks a layout. Extend `smartArt.layout` with `rtl: true` if the layout struct can store it. Otherwise a new flag on the graphic, read by the same layout code.

**SmartArtStylesGallery.** SmartArt Styles. `smartArt.colors` and `smartArt.itemColor` are live. Word's style gallery is more than color (polished, 3-D, and so on). Extend `smartArt.colors` first for the color part of each tile. A tile that changes bevel or 3-D is new, and the docs do not describe those styles.

### Equation

**Equation Options…** Equation › the group is already called Equation Options on the ribbon (`equation_tab.rs`). That group has Display, Inline, Number, and Justification (`equation.display`, `equation.number`, `equation.justify`). Word's dialog also sets the default build-up and the font. Extend `equation.display` and `equation.justify` for the choices the dialog shares with those buttons. A default font for new equations is new. It is not `format.font`.

### Header & Footer

**Show Document Text.** Header & Footer › Options. Docs do not name it. It dims or hides the body while the header is being edited. It does not change the file. `insert.editHeader` and `insert.closeHeader` are live. This is a view flag. New small command, or a parameter on the header edit mode. It must not be saved as document content.

**Insert Alignment Tab.** Header & Footer › Position. Docs do not name it. Word inserts a tab stop that aligns to the left, center, or right margin, used so header text can sit left and right on one line. `hf.position` sets header and footer distance. Tab stops exist for paragraphs. Extend the paragraph tab-stop command with an alignment-tab kind (left, center, right, plus a leader). Do not change `hf.position`. That is the distance from the page edge.

### Outlining

**Show Document** and **Collapse Subdocuments.** Outlining › Master Document. Docs do not name them. The outline commands that exist (`outline.promote`, `outline.collapse`, `outline.showLevel`, and the rest) expand headings in this document. They do not open or collapse other files. Word's master document shows subdocuments as links and can collapse them to a single row. That is new. Do not extend `outline.collapse`. Collapsing a heading and collapsing a subdocument file are different.

## PrezoP — 87

Commit `292f2b16` already bound these, so they are not listed again: Decrease Indent (`format.outdent`), Pen (`draw` ink tool), Animation Delay, Animation Duration, Move Earlier, Move Later (`animation.move`), From Beginning, Use Presenter View, Align Top, Center Vertically, Align Bottom.

`chart.type`, `chart.data`, `chart.options` (title, legend, labels, palette), and `chart.axisTitle` are registered. Several "no command" chart buttons are menus on those.

### Home

**Add-ins.** Home › Add-ins. Docs do not name it. Same as PreseW: no store command. New only as a local add-in list, if one exists. It does not.

**Design Suggestions.** Home › Designer, and the same button on Design. The audit marks it not applicable. PowerPoint calls a design service. Docs do not name it. No command to extend. The button should say the service is not in this app.

**Dictate.** Home › Voice. Not applicable in the audit. No speech-to-text command. Do not extend any present command. Same as PreseW Dictate.

**Find and Replace.** Home › Editing. The checklist row "Find and replace, replace fonts" is partial. Find is live enough that the checklist mentions it. Replace Fonts was given a button in `292f2b16`. Extend the existing find command with a replace-all path if replace is the partial half. Do not add a second searcher.

**Format Object…** Home › Drawing. Docs do not name it. The format pane command used on shapes (`view` selection pane is separate) should open for the selection. Extend the shape format dialog if it is already registered under another name. The audit found no id for this label. If the dialog exists only on Shape Format after this plan, Home's button calls that same command.

**Office Clipboard…** Home › Clipboard. Docs do not name it. PreseW's `edit.clipboardPane` is the multi-item clipboard. If DeckCraft has a single paste only, this is new: a pane of recent copies. Do not extend paste. Paste uses the current clipboard item.

### Insert

**3D Models.** Insert › Illustrations. Docs do not name it. No command. New, and only for a local 3-D file. There is no GitLab reader to pull (see the top of this file).

**Cameo.** Insert › Camera (PowerPoint's cameo group). Docs do not name it. A live camera picture on the slide. Not applicable as a file command. New only with a camera. Out of scope for a file editor. The button should say so.

**Object…** Insert › Text. Docs do not name it. Embedding another program's object. GridCraft marks the same idea `insert.object` as `os` and not implemented. New, and it needs the OS. Do not extend `insert.picture`.

**Screen Recording…** Insert › Media. The checklist row "Record audio / screen recording" is missing. New. It is an OS capture, same class as Screenshot. Record › Screen Recording below is the same command on the Record tab. Write it once.

### Draw

**Brush Pen** and **Fountain Pen.** Draw › Pens. Docs do not name them. Pen was just bound as an ink tool with a fixed color and width. Extend that tool with `mode`, `color`, and `width` for these two pens. No new ink model.

**Can't Repeat.** Draw › the undo cluster. Docs do not name it. This is Repeat when nothing can be repeated. Extend the existing repeat command's disabled state. Not a new command.

**Ink Help.** Draw › Pens. Not applicable. A help link. Same as PreseW Help: no document command.

**Ink Replay.** Draw › Ink. Docs do not name it. WordCraft's notes say Ink Replay exists there. DeckCraft's checklist does not name it. If strokes are already stored in order, a new command plays them back. Do not extend the pen tool. The pen draws. Replay only shows.

**Lasso Select.** Draw › Tools. Docs do not name it. If a selection tool exists for shapes, extend it to ink strokes. The audit found no id. New if ink strokes cannot be selected today.

**Undo Last.** Draw › the undo cluster. Not applicable as its own feature. Extend the existing undo command. Not a new command.

### Design

**SlideThemesGallery.** Design › Themes. Docs do not name the gallery. The checklist treats themes as part of masters and themes (92% in the checklist summary) but this control had no command id. Extend the theme command that already restyles a slide, with a theme name. If the only theme path is "apply the current theme", the gallery is a parameter on that command, not a new theme engine.

### Transitions

**AnimationTransitionGallery.** Transitions › the gallery in the transition group. Docs do not name this control id. The checklist says Transitions are 100%. The gallery of transition kinds is likely already a command under another label, which is why the audit's name match failed. Bind this gallery to that command. Do not write a second transition list. Confirm the id in `ribbon/transitions.rs` before adding anything.

### Slide Show

**Always Use Subtitles** and **Subtitle Settings.** Slide Show › Captions & Subtitles. Both marked not applicable. They need a caption service. No command to extend. The buttons should say subtitles are not in this app.

**Keep Slides Updated.** Slide Show › Set Up. Not applicable. A co-authoring refresh. No command.

**Monitor.** Slide Show › Monitors. Which screen plays the show. `Use Presenter View` is already bound. Extend the presenter command with a monitor id if the window code can list screens. Otherwise new, and it is OS window placement.

**Rehearse with Coach.** Slide Show › Rehearse. Not applicable. An online coach. No command.

### Record

**Clear Recording**, **Preview**, **Reset to Cameo**, **Save as Show**, **Export to Video**, **Screen Recording.** Record tab. The checklist's recording row is missing. Screen Recording is the same command as Insert › Screen Recording. Export to Video and Save as Show write a file. Preview plays the recording. Clear Recording removes it. Reset to Cameo is the camera feature above. One recording model, five commands, all new. Nothing in the registry records the screen. No GitLab recorder to pull.

### Review

**Hide Ink.** Review › Ink. Docs do not name it. WordCraft has `review.hideInk`. If DeckCraft stores ink on the slide, extend the ink tool with a hide flag. If ink is only in the Draw session and not saved, the flag is new and small.

**Mark All as Read.** Review › Comments. Not applicable. Comments would need a read state. If comments exist, extend the comment command with `read: all`. If they do not, this waits on comments. Do not add it as an empty button.

**Show Changes.** Review › Compare. Not applicable. PowerPoint's co-authoring history. Not the GridCraft command of the same name. No local history command to extend. The button should say shared-file history is not in this app.

### View

**Arrange All**, **Cascade**, **Switch Windows.** View › Window. Docs do not name them. PreseW has `view.arrangeAll` and `view.switchWindows`. DeckCraft's audit found no ids under these labels. If a multi-window list exists, extend it. If DeckCraft is one window, Arrange All and Cascade are new and only matter once a second window exists. Switch Windows is the list of those windows.

**Black and White**, **Color**, **Grayscale** is not in this empty-command set. Black and White and Color are View › Color/Grayscale. They change how the show is drawn, not the file's theme. New view flags, unless the print path already has a grayscale switch. The audit found none under these names.

**Grid Settings…** View › Show. Grid and guides may already toggle. Settings is the spacing dialog. Extend the grid toggle with a spacing value. New only for the dialog if the toggle has no parameter.

**Macros.** View › Macros. Docs do not name it. PreciX binds Macros to a dialog. If DeckCraft has no macro runner, this is new. Do not extend the animation player.

**Move Split.** View › Window. Split exists in other apps as `view.split`. If DeckCraft has a split, Move Split drags the divider. Extend that split. If there is no split, both are new and Move Split should not be written first.

### Help

Contact Support…, Feedback, Get PowerPoint Mobile App, Show Training, What's New: same as PreseW Help. No document command. Help itself opens local help or the command search. Six buttons, no new engine.

### Table Design

**Pen Color**, **Pen Style**, **Pen Weight.** Table Design › Draw Borders. PreseW extended `table.borders` for these. DeckCraft's audit still has no id. Extend the table border command with style, width, and color, the way `7843fb762` did for PreseW. One command, three menus.

**Text Fill**, **Text Effects**, **Format Text Effects…** Table Design › WordArt Styles. These are the word-art commands, not table borders. If text fill and text outline exist for shapes, extend them for text inside a cell. The audit found no ids under these labels. New only if cell text cannot take a fill.

### Table Layout

**Lock Aspect Ratio.** Table Layout › Cell Size. Height and width fields were added in `292f2b16` (`table.rowHeight`, `table.columnWidth`). Lock keeps one in proportion when the other changes. Extend those two with a lock flag on the cell. Not a new resize path.

**View Gridlines.** Table Layout › Table. Shows or hides table gridlines on screen. A view flag. New and small, unless the table style already has a "no borders but show grid" switch. The audit found no id.

### Picture Format

**Edit Picture.** Picture Format › Adjust. Not applicable in the audit. Word opens an external editor. No command to extend. The button should say an external editor is not wired.

**Picture Layout.** Picture Format › Picture Styles. Same as PreseW: turn pictures into a SmartArt graphic. DeckCraft's SmartArt checklist area is 50%. Extend the SmartArt insert if it can take pictures as items. Otherwise new, and it depends on SmartArt items existing.

**Picture Quality.** Picture Format › Adjust. Compression or a quality step. The checklist mentions Compress Pictures as its own row elsewhere. If compress exists under another name, extend it with a quality step. The audit found no id for Picture Quality. Do not add a second compressor if compress is already there.

**Selection Pane…** Picture Format › Arrange. `292f2b16` added Selection Pane on Home › Select via `view.pane` with `pane: selection`. This button calls that same command. No new command.

### Shape Format

**Format Object…** Shape Format › Shape Styles. Opens the format pane for the shape. Home's Format Object is the same command. One command, two buttons.

**TextStylesGallery.** Shape Format › WordArt Styles. A gallery of text styles. Extend the text-style or word-art command with a style name. The audit found no id under this gallery name.

### Chart Design

**ChartStylesGallery** and **Quick Layout.** Chart Design › Chart Styles and Chart Layouts. `chart.options` already takes `palette`, `title`, `legend`, `dataLabels`, and `gridlines`. Extend `chart.options`. The gallery and the quick layout are two menus of those fields. No new chart model.

**Refresh Data.** Chart Design › Data. Not applicable in the audit when the chart has no external link. `chart.data` rewrites embedded categories and series. Refresh reloads that embedded data. Extend `chart.data` to re-read. A linked workbook is new and is not in the command today.

**Select Data…** Chart Design › Data. The dialog in front of `chart.data`. Extend `chart.data`. The button opens the dialog. It does not need its own engine command.

**Switch Row/Column.** Chart Design › Data. Extend `chart.data` with a swap of categories and series, same as PreseW's `chart.editData`.

### Format (chart)

`292f2b16` added a Format tab that reuses arrange and size. These nine were not in that tab.

**Format Object…** and **Format Selection.** Format › Current Selection. Same pane as Shape Format's Format Object. One command.

**Format Text Effects…**, **Text Effects**, **Text Fill**, **TextStylesGallery.** Format › WordArt Styles. Same word-art extensions as Table Design. `chart.options` has `textColor` for title, axes, legend, and labels. Extend `chart.options` for a single text color. A full text-fill gallery is the word-art command, not `textColor`.

**Reset to Match Style.** Format › Current Selection. Clears overrides back to `chart.options` defaults. Small new command that writes nulls through `chart.options` (`textColor: null` is already a documented default). Prefer that over a new renderer.

**Selection Pane…** Format › Arrange. Same `view.pane` command as Picture Format. No new command.

**ShapesInsertGallery.** Format › Insert Shapes. The insert-shape command already used on the Insert tab. Bind the gallery to it. No new shapes.

### SmartArt Design

**Add Bullet**, **Move Before**, **Move After.** Create Graphic. Same as PreseW: extend the SmartArt item list. DeckCraft's SmartArt area is 50% in the checklist. If items cannot be listed yet, these three wait on that list. They are not three separate graphic engines.

**Reset Graphic.** Reset. PreseW has `smartArt.reset`. The DeckCraft audit found no id under this label. If a reset exists under another name, bind it. If not, it is the same small command as PreseW: drop formatting and keep the text.

### Slide Master, Handout Master, Notes Master

**Colors** on Slide Master, Handout Master, and Notes Master. One command, three tabs. It is the theme color set, the same family as Design › SlideThemesGallery. Extend the theme command with a color-scheme name. Do not write three copies.

**Insert Slide Master.** Slide Master › Edit Master. Adds another master. If masters can be created by the view command that opens Slide Master, extend that. The audit found no id. New if the file can hold only one master today.

**Handout Orientation** and **Slides Per Page.** Handout Master › Page Setup. Orientation and how many slides are printed on the handout. Extend the print or handout setup if it exists (`view.handoutMaster` is used in tests). These two are parameters on that setup. New only if handout setup cannot store them.

**Notes Page Orientation.** Notes Master › Page Setup. Same, for the notes page. One orientation field. Extend the notes-master setup.

## PreciX — 138

Left out, as marked not implemented in `docs/parity-checklist.md`: Maps (`insert.map`), Timeline (`insert.timeline`), Analyze Data (`data.analyzeData`), From Web (`data.fromWeb`), Show Changes (`review.showChanges`), Translate (`review.translate`), Relationships (`data.relationships`). PivotTable Analyze › Insert Timeline… is the same `insert.timeline` and is left out too.

Commit `94d96804` already bound Format Selection to `chart.formatSelection`, plus many commands that had ids but were not on the ribbon. Those are not listed here.

`insert.chart` already takes `type` of column, bar, line, pie, doughnut, area, scatter, bubble, radar, combo, histogram, pareto, waterfall, funnel, treemap, sunburst, boxWhisker, or stock, and a `subtype`. `chart.set` takes style, width, height, legend, labels, and titles. `chart.switchRowColumn` is registered. `insert.sparkline` takes `type` of line, column, or winLoss, plus `markers`. `slicer.toggle`, `slicer.clear`, and `slicer.delete` are registered. `pivot.collapse` can expand when `collapse` is false.

### Home

**Find & Select.** Home › Editing. Docs do not name it. Find and the Go To dialog. If find is registered under another label, this is a menu on it. The audit found no id for this label. Extend find. Select Objects, if it is in the menu, is the same selection command as Draw › Lasso (`draw.lasso` was just bound).

**Format Cell Alignment**, **Format Cell Font**, **Format Cell Number.** Home › the dialog launchers on Alignment, Font, and Number. Docs do not name these three. They open the Format Cells dialog on one page. If Format Cells exists, extend it with `page: alignment|font|number`. The audit found no ids. One dialog, three buttons. Do not write three formatters.

**Office Clipboard…** Home › Clipboard. Same as PrezoP. A multi-item clipboard pane is new if only one clipboard slot exists.

### Insert

**Illustrations.** Insert › Illustrations is a group (Pictures, Shapes, Icons, SmartArt, Screenshot), not one command. `insert.picture`, `insert.shape`, and `insert.icons` are registered. `insert.smartArt` and `insert.screenshot` are marked not implemented. This control should be a menu of the live insert commands. No new command. SmartArt and Screenshot stay the not-implemented ids.

**Forms.** Insert › Forms. Not applicable. Form controls. Docs do not name it. No form-control command. New only if forms are in scope. They are not in the live catalog under this name.

**Insert Column or Bar Chart**, **Insert Line or Area Chart**, **Insert Pie or Doughnut Chart**, **Insert Scatter (X, Y) or Bubble Chart** (one button; the report split it on the comma), **Insert Hierarchy Chart** (treemap and sunburst), **Insert Statistic Chart** (histogram, pareto, box and whisker), **Insert Waterfall, Funnel, Stock, Surface, or Radar Chart**, **Insert Combo Chart.** Insert › Charts. Each is a menu of `insert.chart` types and subtypes listed above. Surface is the one type not in that parameter list. Extend `insert.chart` for every type it already names. Surface is the only new type, and only if it is worth a chart kind of its own. Combo is already a type.

**Column**, **Line**, **Win/Loss.** Insert › Sparklines. These three also appear on the Sparkline tab. `insert.sparkline` already takes those types. Bind the buttons. No new sparkline type.

### Draw

**Brush Pen**, **Fountain Pen**, **Pencil.** Draw › Pens. `draw.pen` was just bound with a color and width. Extend `draw.pen` with the pen kind. No new ink store.

**Action Pen.** Not applicable. An ink gesture that runs an action. No command. Do not extend `draw.pen` until gestures exist.

**Can't Repeat** and **Can't Undo.** The disabled Repeat and Undo buttons. Extend undo and repeat. Not new commands.

**Ink Help.** A help link. No document command.

**Ink Replay.** Play stored strokes in order. New if strokes are kept. `draw.inkToShape` converts a stroke. It does not replay one.

**Ink to Math.** Draw › Convert. Docs do not name it. WordCraft marks `draw.inkToMath` as not live (`os`, handwriting recognition). `draw.inkToShape` is the local converter. Do not extend it to math. New only with a recogniser. Otherwise the button says it is not available.

### Page Layout

**Sheet Options.** Page Layout › Sheet Options. View or print gridlines and headings. Width, Height, and Scale were just bound to `pageLayout.scaleToFit`. Extend the page-setup command (`pageLayout.pageSetup` was just bound) with the sheet checkboxes. Not a new page model.

### Formulas

**Insert Python**, **Editor**, **Initialization**, **Reset.** Formulas › Python. All four are marked not applicable. They are Excel's Python cell feature. No formula command should grow a Python runtime for these. The buttons should say Python cells are not in this app.

### Data

**Data Model.** Data › Data Tools. Docs do not name it. `data.relationships` is the model and is one of the seven left out. This button opens that model. Do not write it while Relationships is left out.

**From Picture.** Data › Get & Transform Data. Docs do not name it. A picture of a table becomes cells. New, and it needs recognition. `insert.picture` only places a picture. Do not extend it.

**Workbook Links.** Data › Queries & Connections. Links to other workbooks. `data.queriesConnections` was just bound. Extend it if it already lists connections. A workbook link that fetches another file is new.

**ConvertToLinkedEntity**, **Existing Connections**, **Recent Sources.** Marked not applicable. Online data types and connection lists. `data.stocks` and `data.geography` are marked not implemented in the same family. No local command to extend. The buttons should say the service is not in this app.

### Review

**Check Performance.** Review › Performance. Docs do not name it. Word's button checks workbook size and calculation. A new small report if the engine can count used cells and volatile formulas. There is no command under this name. Workbook Statistics was a different button and is not in this empty set.

**Hide Ink.** Review › Ink. Same as PrezoP. A hide flag on ink. Extend `draw.pen`'s stored strokes with `hidden`. New flag, same strokes.

**Unshare Workbook.** Review › Protect or Changes. Not applicable. Co-authoring. No command.

### View

**Reset Window Position.** View › Window. Same as PreseW. Extend the window arrange command if one exists. `view.split`, hide, and unhide were just bound. Reset is the frame, not the split.

**Synchronous Scrolling** and **View Side by Side.** View › Window. They need two windows. New, and only after a second window exists. PreseW has `view.syncScroll` and `view.sideBySide` under those names. Copy the behaviour, not by pulling code from GitLab. There is no GitLab source for it.

**Switch Sheet View.** View › Sheet View. A saved view of filters and hidden rows. `view.customViews` was just bound. Extend that if a custom view stores filters. Sheet View in Excel is the shared-workbook version of the same idea. If custom views are local only, say so on the button. Do not add a sharing service.

**Focus Cell.** View › Show. Highlights the row and column of the active cell. A view flag. New and small.

**Navigation.** View › Show. The navigation pane of sheets and objects. New pane, unless the sheet list already is that pane. Then this button toggles it.

**Exit** and **Keep.** View › Sheet View, the buttons that leave a sheet view or keep it. They belong to Switch Sheet View. Extend `view.customViews`. Not two new models.

**Data Type Icons.** Not applicable. Icons for linked data types (`data.stocks`, `data.geography`), which are not implemented. No command.

### Automate

**OfficeScriptsGallery** and **View Scripts.** Automate › Scripting. Not applicable. Office Scripts are a cloud service. `automate.newScript` was just bound and is the local script button. Do not extend it into a cloud gallery. The two buttons should say the service is not in this app.

### Help

Community, Contact Support…, Excel Blog, Feedback, Get Excel Mobile App, Show Training, What's New: no document command. Same as the other Help tabs. **Help** opens local help or command search. Eight buttons, no new engine.

### Table Design

**Export**, **Open in Browser**, **Unlink.** Table Design › External Table Data. All three marked not applicable. They belong to a table linked to a web or SharePoint list. `data.fromWeb` is one of the seven left out. Do not write these while that link does not exist.

### Slicer

`slicer.toggle`, `slicer.clear`, and `slicer.delete` exist. The insert command `table.insertSlicer` was just bound.

**SlicerStyles.** Slicer › Slicer Styles. A style name on the slicer. Extend the slicer object with `style` if the struct stores colors. The audit found no style id. New field, same slicer.

**Slicer Caption.** Slicer › Slicer. The title text. Extend the slicer with `caption`. Small.

**Columns.** Slicer › Arrange or Buttons. How many columns of buttons. Extend the slicer with `columns`. Small.

**Height**, **Width**, **Shape Height**, **Shape Width.** Slicer › Size. One size command with width and height. The four buttons are the two pairs Word shows (the size boxes and the shape-size labels). Extend the slicer, or `chart.set`-style width and height if the slicer is stored as a shape. Not four commands.

**Size and Properties.** Slicer › Size. The dialog for those fields plus position. Extend the same size fields. The dialog is UI.

**Slicer Settings…** Slicer › Slicer. Caption, sort, hide items with no data. Extend caption, and add the hide-empty flag if it is not stored. One dialog.

**Report Connections…** Slicer › Slicer. Which pivot or table the slicer filters. `slicer.toggle` already filters by the slicer's column. Connections are which caches listen. New if a slicer is tied to one table only and Word's dialog attaches more. Extend the slicer's source list if it already has one.

### Chart Design

**ChartStylesGallery.** Chart Design › Chart Styles. `chart.set` takes `style`. Bind the gallery to it. No new command. Quick Layout, Change Colors, and Switch Row/Column already have ids (`chart.quickLayout`, `chart.changeColors`, `chart.switchRowColumn`) and were bound or were not in the empty-command set.

### Format (chart)

`chart.set` takes `width`, `height`, `style`, fill-related fields. `chart.shapeFill` and `chart.shapeOutline` were just bound. `chart.formatSelection` was just bound.

**Shape Height** and **Shape Width.** Format › Size. Extend `chart.set` `width` and `height`.

**Size and Properties.** Format › Size. The dialog for those fields. Same command.

**ShapeStylesGallery.** Format › Shape Styles. Extend `chart.set` `style`, or `chart.shapeFill` and `chart.shapeOutline` together. One gallery.

**Shape Effects.** Format › Shape Styles. Shadow, glow, and soft edges on the chart shape. `chart.set` does not list effects. New parameters on `chart.set` if the chart shape stores an effect. Do not add a second shape model.

**Change Shape.** Format › Insert Shapes. `insert.shape` takes a kind. Changing the chart's outer shape is not inserting a shape. New and small only if the chart stores a preset shape. Otherwise leave it until charts are shapes.

**ShapesInsertGallery.** Format › Insert Shapes. Bind to `insert.shape`. No new shapes.

**Text Fill**, **Text Outline**, **Text Effects**, **Format Text Effects…**, **TextStylesGallery.** Format › WordArt Styles. `chart.set` has titles and legend, not word-art fill. Text fill and outline are new parameters on the chart's text, or the same word-art fields if chart text uses them. One text-style path, five buttons.

**Alt Text.** Format › Accessibility. The picture command already takes `alt` on `insert.picture`. A selected chart or shape needs the same field. Extend the object with `alt`. The dialog is UI. Shape Format's Alt Text is this same command.

**Reset to Match Style.** Format › Current Selection. Write the style defaults back through `chart.set`. Small command, same writer.

**Format Object…** Format › Shape Styles. Same dialog as Format Selection (`chart.formatSelection`), opened on the shape page. Extend that command with a page. Not a new dialog.

### Picture Format

`insert.picture` takes path, size, alt, and placement (`cell` or `overCells`).

**Place in Cell.** Picture Format › Arrange or Picture Layout. Extend `insert.picture` placement, or a follow-up that sets `placement: cell` on the selected picture. Not a new picture type.

**Change Picture.** Picture Format › Adjust. Replace the file, keep size and place. Extend the picture object with a new path. New only if pictures cannot be swapped today.

**Reset Picture.** Picture Format › Adjust. Restore size and crop. Extend the picture with a reset that puts back the original size. Small.

**Compress Pictures…** Picture Format › Adjust. Rewrite the stored image smaller. New. `insert.picture` does not recompress.

**Picture Border.** Picture Format › Picture Styles. A line around the picture. Extend the picture with a border color and width, the way PreseW's `picture.border` does. New field if the picture has no line.

**PictureStylesGallery.** Picture Format › Picture Styles. Presets of border and shadow. A `style` on the picture that sets those fields. Extend. The gallery is UI.

**Picture Effects** and **Artistic Effects.** Picture Format › Picture Styles and Adjust. Effects are a field on the picture. PreseW's `picture.effects` is the pattern. New field if GridCraft pictures store none. One field, two menus (artistic versus shadow and glow).

**Corrections** and **Transparency.** Picture Format › Adjust. Brightness, contrast, and transparency. New fields on the picture. Not a new image loader.

**Remove Background.** Picture Format › Adjust. New. No nearby command edits pixels that way.

**Picture Layout.** Picture Format › Picture Styles. Turn the picture into a diagram. `insert.smartArt` is marked not implemented. Do not write Picture Layout until that diagram command exists.

### Shape Format

Same size, style, text, and alt commands as Format, on a shape from `insert.shape` (`kind`, `fill`, `line`, `width`, `height`, `text`).

**Shape Height**, **Shape Width**, **Size and Properties.** Extend `insert.shape`'s width and height on the selected shape.

**ShapeStylesGallery**, **Shape Effects.** Extend fill and line. Effects are a new field, same as the chart.

**ShapesInsertGallery.** Bind to `insert.shape`.

**Edit Shape.** Change the kind, or edit points. Extend `insert.shape`'s `kind` for Change Shape. Edit Points is new.

**Text Fill**, **Text Outline**, **Text Effects**, **Format Text Effects…**, **TextStylesGallery.** The shape's text. `insert.shape` takes `text` but not a text fill. New text-style fields, one path.

**Format Object…** The format dialog. Same as the chart's Format Object, with the shape's fields.

**Alt Text.** Extend the shape with `alt`, same as the picture.

### Sparkline

`insert.sparkline` creates one. The Sparkline tab edits the selected one. Column, Line, and Win/Loss on this tab set `type`. Markers sets `markers`. Those four extend `insert.sparkline` on the selected cell. Bind them.

**Edit Data.** Change `range` or `location`. Extend the selected sparkline. The dialog is UI.

**First Point**, **Last Point**, **High Point**, **Low Point**, **Negative Points**, **Marker Color**, **Sparkline Color**, **SparklineColorStyleGallery.** The insert command's parameter list is only range, location, type, and markers. Point colors and the line color are new fields on the sparkline. One color struct, eight buttons. The style gallery is a preset of that struct.

### PivotTable Analyze

`pivot.collapse` expands when `collapse` is false. `pivot.refresh`, `pivot.changeSource`, `pivot.fieldList`, `pivot.valueSettings`, `pivot.subtotals`, `pivot.grandTotals`, and `pivot.reportLayout` were just bound.

**Expand Field.** Extend `pivot.collapse` with `collapse: false`. No new command.

**Field Headers.** Show or hide the field-name row. `pivot.layout` stores layout, subtotals, and grand totals. Extend `pivot.layout` with `fieldHeaders`. Small.

**Fields, Items, & Sets.** Calculated fields and named sets. `pivot.valueSettings` changes a value field's function. A calculated field is new. Do not hide it inside `valueSettings`. Sets are the data-model feature left out with Relationships. The calculated-field half can be written. The set half should wait.

**Filter Connections…** Which slicers filter this pivot. The other side of Slicer › Report Connections. One connection list, two buttons. New if the pivot does not store slicer ids.

**Move PivotTable.** Place the pivot on another cell or sheet. `chart.move` was just bound for charts. A pivot move is the same idea and is new for pivots. Extend only if the pivot writer already takes a destination cell.

**OLAP Tools.** Not applicable. Server cubes. No command.

**PivotField Name** and **PivotTable Name.** Rename. `pivot.valueSettings` can set a value field's `name`. Extend that for a value field. A row or column field name, and the pivot's own name, need the same treatment on `pivot.layout` or the pivot object. One rename parameter each. Not new objects.

### Design (pivot)

**Blank Rows**, **Column Headers**, **Row Headers.** Design › Layout and Layout › PivotTable Style Options. `pivot.layout` and `pivot.reportLayout` are live. Banded rows and columns were just bound with `table.bandedRows` and `table.bandedColumns`. Blank rows and the header flags are the same family. Extend `pivot.layout`. Do not add a second style engine.

## What to write first

The extensions are smaller than the new commands, and several buttons share one of them.

1. PreseW chart menus on `chart.title`, `chart.legend`, `chart.dataLabels`, `chart.series`, and `chart.editData` (Quick Layout, Change Colors, Switch Row/Column, the style gallery, Chart Elements).
2. PreseW `shape.size`, `shape.change`, `picture.effects`, and `view.formatShapePane` for the Shape Format and chart Format pairs.
3. PrezoP `chart.options` and `chart.data` for the five Chart Design buttons, and `table` borders for the three pens.
4. PreciX `insert.chart` for the eight chart menus, `insert.sparkline` for Column, Line, Win/Loss, and Markers, and `chart.set` for chart size and style.

New commands that do not extend a neighbour, and that are not an online service: PreseW master-document Show Document and Collapse Subdocuments, alignment tabs, and Insert Cells when the shift is not a whole row or column. PrezoP screen recording and the rest of the Record tab. PreciX picture compress, corrections, transparency, remove background, and sparkline point colors.
