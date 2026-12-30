use crate::actions::Actions;
use crate::core::api::Backend;

pub struct Controller<'a> {
    backend: &'a Backend,
}

impl<'a> Controller<'a> {
    pub fn new(backend: &'a Backend) -> Self {
        Controller { backend }
    }

    pub fn enter(&self, selected: Option<usize>) {
        let actions = Actions::actions();
        if let Some(idx) = selected {
            let chosen_action = &actions[idx];

            match chosen_action {
                Actions::AddArtist => println!("haha"),
                Actions::DownloadArtistContent => println!("heheh"),
            }
        }
    }
}
