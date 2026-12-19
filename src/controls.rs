pub enum Actions {
    AddArtist,
    DownloadArtistContent,
}

impl Actions {
    pub fn as_str(&self) -> &'static str {
        match self {
            Actions::AddArtist => "Add Artist",
            Actions::DownloadArtistContent => "Download Artist Content",
        }
    }
    pub fn actions() -> Vec<Actions> {
        Vec::from([Actions::AddArtist, Actions::DownloadArtistContent])
    }

    pub fn actions_str() -> Vec<&'static str> {
        Actions::actions().iter().map(|a| a.as_str()).collect()
    }
}

pub fn enter(selected: Option<usize>) {
    let actions = Actions::actions();
    if let Some(idx) = selected {
        let chosen_action = &actions[idx];

        match chosen_action {
            Actions::AddArtist => println!("haha"),
            Actions::DownloadArtistContent => println!("heheh"),
        }
    }
}
