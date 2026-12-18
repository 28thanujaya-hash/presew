# PreseW changes from storytold/wordcraft

One line per listed pull request.

- #6185 Split view: skipped. The page-view code has been rewritten, so the merge conflicts are structural.
- #7831 Charts from Word are editable: added.
- #2719 Format Axis and Format Series: added. Kept the in-place Word chart editing from #7831.
- #6453 More preset shapes: skipped. Large conflicts in the shape code. #2393 is the older copy of the same change and was not merged.
- #542 Shapes gallery: skipped. Large conflicts.
- #5064 Default table style: skipped. The pull request edits files this branch has removed.
- #2308 Theme table borders: skipped. The pull request edits files this branch has removed.
- #6092 Table style shading: skipped. Conflicts in the table layout code.
- #4045 Comment replies: skipped. The pull request edits files this branch has removed.
- #1781 Border Styles gallery: skipped. Large conflicts.
- #2204 Border line styles: skipped. Large conflicts.
- #2027 Picture crop: skipped. Large conflicts.

## 2026-12-18: after Cursor's button test

- Latest storytold/wordcraft main (up to 2026-12-18): added. Two small clashes (a test file and a docs table), kept both sides.
- #6286 First start takes the Windows account's name as the user name (replaces "WordCraft User"): added. Two small clashes in Cargo.toml and contributors list, kept both sides.
- #9326 Picture Format › Border: colours, No Outline, weights and dashes (includes #9275): added, no clashes.
- #3367 / #2091 Header & Footer tab: skipped. Written for code from October; the ribbon code has been rewritten since. The tab is still missing, so it needs writing fresh.
- #6744 Outline view Expand level by level: skipped. Clashes; the Outlining buttons already work (the test had nothing collapsed to expand).
- #6479 Insert Cells / Delete Cells options, #4766 Table Design pen (Line Style, Weight, Pen Color), #6597 more picture options: skipped for now. Clashes in table and picture code.
- #2901 Insert › WordArt: skipped. Hundreds of clashes (very old).
- Not bugs (button test mistakes): cell alignment buttons were clicked on empty cells; Table Design tick boxes were clicked on a plain grid table, which has no banding to show (Word shows no change there either); Outlining Expand/Collapse/Move had nothing to act on.
