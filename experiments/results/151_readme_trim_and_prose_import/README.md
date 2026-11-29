# 151: README trim, the planner's prose form, laptop-width Buildings cards

- `check.mjs`: the browser check (a `vite preview` build, `everything` scenario): the Buildings
  grid's columns and rows, every card's width and wrapped lines, then the main panels for
  sideways overflow. `HH_W` sets another window width, `HH_MINW` tries another card minimum
  without a rebuild.
- [1440x900](151_buildings_1440_after.png): the cards grid is 712 px wide, so 2 columns at
  either 290 or 250 px. A third column needs a card minimum of 232 px or less, and at 230 px
  every card's effect lines and bottom row wrap (with 96 px art).
- [1520 wide](151_buildings_1520.png): 250 px gives 3 columns of 257 px (290 needed a 1,600+ px
  window). The art there is 76 px, and the Sell 1 / Sell All pair wraps as one, to the right.
