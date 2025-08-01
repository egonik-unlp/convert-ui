pub fn test() -> &'static str {
    return "hola";
}

#[repr(C)]
#[derive(Debug)]
struct Str {
    pub ptr: *const u8,
    pub len: usize,
}
impl Str {
    pub fn new(string: &str) -> Str {
        return Str {
            ptr: string.as_ptr(),
            len: string.len(),
        };
    }
}
impl From<&str> for Str {
    fn from(value: &str) -> Self {
        return Str {
            ptr: value.as_ptr(),
            len: value.len(),
        };
    }
}
#[repr(C)]
#[derive(Debug)]
pub struct Query {
    pub name: Str,
    pub album: Str,
    pub artist: Str,
}

impl Query {
    pub fn new(name: &str, album: &str, artist: &str) -> Self {
        return Query {
            name: name.into(),
            artist: artist.into(),
            album: album.into(),
        };
    }
}
#[repr(C)]
#[derive(Debug)]
pub struct Response {
    name: Str,
    album: Str,
    artist: Str,
}

#[derive(Debug)]
struct RustResponse {
    name: String,
    album: String,
    artist: String,
}
impl Response {
    fn stringify(self) -> RustResponse {
        return RustResponse {
            name: self.name.to_string(),
            album: self.album.to_string(),
            artist: self.artist.to_string(),
        };
    }
}
impl ToString for Str {
    fn to_string(&self) -> String {
        let bytes = unsafe { std::slice::from_raw_parts(self.ptr, self.len) };
        let hr = std::str::from_utf8(bytes).unwrap();
        return hr.to_owned();
    }
}
// TODO:  Definir interfaz segura para el resto del programam:
unsafe extern "C" {
    fn query_song(query: Query) -> Response;
}

pub fn query(query: Query) -> Response {
    let result = unsafe { query_song(query) };
    return result;
}
