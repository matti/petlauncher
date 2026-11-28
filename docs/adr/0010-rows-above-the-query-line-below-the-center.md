# Below the center the rows go up from the query line

Status: accepted. Changes ADR 0007 for the positions below the center. Extends ADR 0009: a moved place is the place of the query line.

The rows of the launcher went down from the query line (ADR 0007). The extension places the window only at the map, and Mutter keeps the top of a window that changes its size. Thus at the positions `lower-third`, `lower-quarter` and `bottom` of the setting `window_position`, the rows went below the screen. A headless test measured 221 of 309 pixels below the screen at `bottom`. With 8 rows (453 pixels), `lower-quarter` and `lower-third` also went past the edge of a monitor that is 1200 pixels high.

Below the center, the rows are above the query line:

- The program puts the rows, the separator and the notices above the query line. The best row is next to the query line, and the arrow keys go the same way on the screen: Up goes to the next row.
- The extension keeps the bottom of the window at the bottom of the query line, at the map and at each `size-changed` of the window while it shows. The query line keeps its place for each height, as in ADR 0007.
- A moved place and a pinned place are the place of the query line. Thus the query line stays there when the rows change, and the pin keeps it. A pinned place is `custom`, and its rows go down.

The positions are in `WindowPosition::rows_above` in `petlauncher-config` and in `ROWS_ABOVE` in `launcher.js`.

## Considered Options

- The extension moves the window up when its rows go below the work area. The query line moves while the owner types, at each change of the number of rows.
- The extension moves the window up one time at the first rows, so that 8 rows fit. The query line jumps one time in each show.
- Rows above the query line. The owner selected this option.

## Consequences

- The program and the extension must have the same positions: change `rows_above` and `ROWS_ABOVE` together.
- With a program that has this change and an extension that does not have it, a position below the center opens at the center, and the query line moves down when the rows come. GNOME Shell loads the new extension at the next login.
- The extension moves the window at each change of its height while the rows are above. In the headless test, each painted frame had the same bottom edge (docs/gnome-extension.md).
