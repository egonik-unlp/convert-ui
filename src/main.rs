use internals::{Query, Response};
use leptos::{
    ev::SubmitEvent,
    html,
    prelude::*,
    tachys::{html::node_ref::node_ref, renderer::dom::Node},
};
fn main() {
    let query = Query::new("where the wild roses grow", "", "kilie minoug");
    let response = internals::query(query);
    println!("{:?}", response);
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    view! { <SearchBox /> }
}

fn SearchBox() -> impl IntoView {
    let (track, set_track) = signal("".to_owned());
    let track_node_ref: NodeRef<html::Input> = NodeRef::new();
    let (album, set_album) = signal("".to_owned());
    let album_node_ref: NodeRef<html::Input> = NodeRef::new();
    let (artist, set_artist) = signal("".to_owned());
    let artist_node_ref: NodeRef<html::Input> = NodeRef::new();
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let value_track = track_node_ref.get().expect("track should be set").value();
        set_track.set(value_track);

        let value_album = album_node_ref.get().expect("album should be set").value();
        set_album.set(value_album);

        let value_artist = artist_node_ref.get().expect("artist should be set").value();
        set_artist.set(value_artist);
    };
    view! {
        <form on:submit=on_submit>
            <input type="text" value=track node_ref=track_node_ref />

            <input type="text" value=album node_ref=album_node_ref />

            <input type="text" value=artist node_ref=artist_node_ref />
            <input type="submit" value="Submit" />
        </form>
        <div>
            <p>"Track es :" {track}</p>
            <p>"Artist es: "{artist}</p>
            <p>"album es  "{album}</p>

        </div>
    }
}
