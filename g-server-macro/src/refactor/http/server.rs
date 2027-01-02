pub(crate) struct HttpServer {
    pub name: (),
    pub ip: (),
    pub port: (),
    pub body: HttpServerBody,
}

pub(crate) struct HttpServerBody {
    context: (),
    config: (),
    routes: (),
    groups: (),
}
