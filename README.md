## Headless Train
**A terminal based, interactive map that fetches train open data and show them as points in the map, when selected, gives more info abt the train**

[<img src="demo.svg">](https://asciinema.org/a/1277205)

### Current Features
- An Interactive Map
- Pins showcasing live trains
- Each visible pin can be normalized version of many hence when selected, you need to select which specific pin(train)
- View Each Pin data like 

### Installation and Play
- Git clone this repo or download the source code and unzip
- `cd headless_train`
- Add `MAPTILER_API_KEY` as Environment Variable (`export MAPTILER_API_KEY=VALUE` for linux and Mac) <- Ask me in [email](mailto:sakg.dev.14@gmail.com) if u don't have api key
- cargo run and Enjoy tracking trains

### Controls
- Arrow Keys or `hjkl` for Map Movement.
- Tab for selecting different Normalized Pins then Enter for selecting one
- Arrow Up/Down or `k` `j` for navigating through the list of Pins then Enter for Selecting
- Esc for closing the Right Panel

### Note
- Application hasn't been fully tested so if it panics and terminal freezes, just type `reset` and enter to disable terminal raw mode
- Needs internet connection to fetch Map Vector tiles and live train data
- Application hasn't been optimized soooo expect some latency

### AI Usage
NONE
