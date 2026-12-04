## Headless Train
A terminal based, interactive map that fetches train open data and show them as points in the map, when selected, gives more info abt the train

## Steps:
- [x] Interactive Terminal Map
    - [x] Setting up constants, do calculations to figure out which Vector tiles to fetch
    - [x] Fetch Vector tiles
    - [x] Read PBF file and parse Vector Tile
    - [x] Calculate which part of tile to render
    - [x] Turn each feature into ascii
    - [x] Render
    - [x] Add controls
- [x] Structured Code
- [ ] Live Train data
    - [ ] Have a unified way from multiple source for multiple countries
    - [ ] show as points in the buffer
    - [ ] make it searchable and visually good
    - [ ] when clicks, open a side panel with info and closes when esc
- [ ] Optimization
