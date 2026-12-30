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

