fn get_env_var(name: &str) {
    env::var(name).expect("Unable to get environment variable")
}

fn download_visible_tile_files(&visible_tile_positions: Vec<u32, u32>, zoom: u32, source: &str) -> {
    let key = get_env_var("MAPTILER_API_KEY");

    let mut visible_tile_files = vec!();
    for visible_tile_position in visible_tile_positions {
        let TileGridPos{x, y} = visible_tile_position;
        let url = format!("{source}/tiles/countries/{zoom}/{x}/{y}.pbf?key={key}");
        let file = Download::new(&url).file_name(Path::new(&format!("{x}-{y}.pbf")));
        visible_tile_files.push(file);
    }

    let dl_dir = utils::create_and_get_dl_dir(zoom);
    let mut dl = Builder::default()
        .connect_timeout(Duration::from_secs(DOWNLOAD_TIMEOUT))
        .download_folder(&dl_dir)
        .parallel_requests(PARALLEL_DOWNLOAD_LIMIT)
        .build().unwrap();

    let file_responses = dl.download(&visible_tile_files).unwrap();
    for file_res in file_responses {
        match file_res {
            Ok(_) => (),
            Err(e) => match e {
                Dl_Error::Download(d_s) => eprintln!("!Alert: The tile file already exists: {}", d_s.file_name.into_string().unwrap()),
                _ => panic!("Unable to download the tile file")
            }
        }
    }
    dl_dir
}
