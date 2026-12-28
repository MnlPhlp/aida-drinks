# Drink catalog

`drinks.csv` is the source of truth: one row per orderable item (drink + size). To correct a price on board, edit
`price_eur` and set `price_status` to `corrected`, or do it in the app. Never change an `id`, the drink log refers to it.

The file is compiled into the app. Corrections made on the phone stay on the phone; "Daten teilen" exports a `drinks.csv`
in this format, which can replace this file. The log stores only drink and time, so a corrected price applies to
everything already logged.

## price_status

| Value | Items | Source |
|---|---|---|
| `menu` | 232 | AIDA general bar menu, "Stand 01.11.2025" ([PDF](https://cdn.kreuzfahrtlupe.de/wp-content/uploads/2026/11/aida-getraenkekarte.pdf), [transcription](https://www.kreuzfahrtlupe.de/aida-getraenkekarte/)) |
| `photo` | 33 | Photo of the on-board Starbucks menu, April 2026 ([page](https://www.kreuzfahrtlupe.de/aida-getraenkepakete/)) |
| `outdated` | 9 | Brauhaus, AIDAcosma menu from March 2022 ([PDF](https://www.cruisetricks.de/wp-content/uploads/2022/03/aida-cosma-restaurants-maerz-2022.pdf)) |

## Package coverage

`fun` and `all_in` follow the package symbols in the bar menu. `coverage_status = inferred` marks 9 items without a
clear symbol (bottled water, kombucha, Charitea, latte macchiato, cocoa, Tea Spa Magica, syrup): check them on board.

- Not in any package: Starbucks, Brauhaus beer, champagne, wine and sekt by the bottle, most spirit brands, and
  everything from bar- or restaurant-specific menus and promotions.
- Alcohol-free versions of cocktails (Mojito etc.) are only in ALL IN. FUN covers Juicy Cocktails and alcohol-free Sprizz.
- Drinks at the buffet restaurants during opening hours are free for everyone, so logging them would distort the comparison.

`packages.csv` holds example prices from one 7-day AIDAmar trip. Package prices depend on the trip, take yours from myAIDA.
