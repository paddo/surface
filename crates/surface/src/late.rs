use crate::{
    held::tag_end,
    http::{Ask, escape, settled},
};
use axum::{
    body::Body,
    response::{IntoResponse, Response},
};
use futures_util::{
    FutureExt, StreamExt,
    future::ready,
    stream::{FuturesUnordered, once},
};
use std::{convert::Infallible, ops::Range, panic::AssertUnwindSafe, pin::Pin, time::Duration};
use surface_view::View;
use tokio::time::timeout;

pub(crate) const MODULE: &str = "@surface/arrivals";
const LONG: Duration = Duration::from_secs(30);

pub(crate) struct Late {
    id: String,
    draw: Pin<Box<dyn Future<Output = Result<View, Response>> + Send>>,
}
impl Late {
    pub(crate) fn new<E: IntoResponse>(id: String, draw: impl Future<Output = Result<View, E>> + Send + 'static) -> Late {
        Late { id, draw: Box::pin(draw.map(|v| v.map_err(E::into_response))) }
    }
}

pub(crate) struct Coming {
    name: String,
    late: Late,
    holder: String,
    from: String,
}
impl Coming {
    async fn chunk(self, ask: Ask) -> String {
        let Coming { name, late: Late { id, draw }, holder, from } = self;
        let failed = |why: String| {
            eprintln!("`{id}` on {} {why}", ask.address());
            marked(&holder, "data-state", "failed")
        };
        let part = match timeout(LONG, AssertUnwindSafe(draw).catch_unwind()).await {
            Ok(Ok(Ok(v))) => match element(v.as_str(), &id) {
                Some(e) => marked(&v.as_str()[e], "data-own", &from),
                None => failed("was drawn with no element of that id".into()),
            },
            Ok(Ok(Err(r))) => failed(format!("answered {}", settled(r, &ask).status())),
            Ok(Err(_)) => failed("panicked".into()),
            Err(_) => failed(format!("took more than {} seconds", LONG.as_secs())),
        };
        format!("<template for=\"{name}\">{part}</template><!---->")
    }
}

pub(crate) fn place(ask: &Ask, body: &mut String, all: Vec<Late>) -> Vec<Coming> {
    let mut coming: Vec<Coming> = vec![];
    for late in all {
        let found = element(body, &late.id).and_then(|e| {
            let head = &body[e.start..e.start + tag_end(&body[e.start..])?];
            Some((e.clone(), head.split_once(" data-from=\"")?.1.split_once('"')?.0.to_string()))
        });
        let Some((at, from)) = found else {
            eprintln!("`{}` on {} has no element with that id and a `from` to hold its place", late.id, ask.address());
            continue;
        };
        let (name, holder) = (format!("part-{}", coming.len()), body[at.clone()].to_string());
        body.replace_range(at, &format!("<?start name=\"{name}\">{}<?end>", marked(&holder, "data-state", "coming")));
        coming.push(Coming { name, late, holder, from });
    }
    if !coming.is_empty() {
        let ids: Vec<&str> = coming.iter().map(|c| &*c.late.id).collect();
        *body += &format!("<div data-island=\"{MODULE}\" data-load=\"idle\" data-parts=\"{}\" hidden></div>", escape(&ids.join(" ")));
    }
    coming
}

pub(crate) fn stream(ask: &Ask, start: String, coming: Vec<Coming>, end: &'static str) -> Body {
    let parts: FuturesUnordered<_> = coming.into_iter().map(|c| c.chunk(ask.clone())).collect();
    Body::from_stream(once(ready(start)).chain(parts).chain(once(ready(end.into()))).map(Ok::<_, Infallible>))
}

fn marked(element: &str, name: &str, value: &str) -> String {
    let to = element.find([' ', '>', '/']).unwrap_or(0);
    format!("{} {name}=\"{value}\"{}", &element[..to], &element[to..])
}

fn element(html: &str, id: &str) -> Option<Range<usize>> {
    let start = html[..html.find(&format!(" id=\"{}\"", escape(id)))?].rfind('<')?;
    let tag = &html[start + 1..start + html[start..].find([' ', '>'])?];
    let (mut at, mut deep) = (start, 0);
    loop {
        at += html[at..].find('<')?;
        let rest = &html[at..];
        let to = at + tag_end(rest)? + 1;
        if rest[1..].strip_prefix(tag).is_some_and(|r| r.starts_with([' ', '>'])) {
            deep += 1
        } else if rest[1..].strip_prefix('/').and_then(|r| r.strip_prefix(tag)).is_some_and(|r| r.starts_with('>')) {
            deep -= 1
        }
        at = to;
        if deep == 0 {
            return Some(start..at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, http::tests::surface};
    use axum::{Router, extract::Request, http::StatusCode, routing::get};
    use flate2::write::GzDecoder;
    use std::{
        io::Write,
        sync::{Arc, Mutex},
    };
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::{TcpListener, TcpStream},
        sync::oneshot,
        time::sleep,
    };
    use tower::ServiceExt;

    const PAGE: &str = "<main id=\"main\"><section id=\"a\" data-from=\"/a?x=1&amp;y\"><section>a waits</section></section><section id=\"b\" data-from=\"/b\">b waits</section><p>after</p></main>";
    type Drawn = Result<View, StatusCode>;

    fn drawn(id: &str) -> Drawn {
        Ok(View::kept(&format!("<section id=\"{id}\">{id} came</section>")))
    }
    async fn page(
        ask: &Ask,
        d: Document,
        a: impl Future<Output = Drawn> + Send + 'static,
        b: impl Future<Output = Drawn> + Send + 'static,
    ) -> Response {
        ask.show(d).part("main", async || Ok(View::kept(PAGE))).late("a", a).late("b", b).send().await.into_response()
    }
    fn app<F: Future<Output = Drawn> + Send + 'static>(d: Document, a: impl Fn() -> F + Clone + Send + Sync + 'static) -> Router {
        surface().around(Router::new().route("/", get(move |ask: Ask| async move { page(&ask, d, a(), async { drawn("b") }).await })))
    }
    async fn whole(app: Router, address: &str) -> String {
        let r = app.oneshot(Request::get(address).body(Body::empty()).unwrap()).await.unwrap();
        String::from_utf8(axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap().to_vec()).unwrap()
    }
    async fn asked(all: Router, coding: &str) -> TcpStream {
        let on = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut c = TcpStream::connect(on.local_addr().unwrap()).await.unwrap();
        tokio::spawn(axum::serve(on, all).into_future());
        c.write_all(format!("GET / HTTP/1.0\r\nhost: app.test\r\naccept-encoding: {coding}\r\n\r\n").as_bytes()).await.unwrap();
        c
    }

    #[derive(Clone, Default)]
    struct Heard(Arc<Mutex<Vec<u8>>>);
    impl Write for Heard {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    struct Reading {
        from: TcpStream,
        heard: Heard,
        into: Box<dyn Write>,
    }
    impl Reading {
        async fn new(mut from: TcpStream, coding: &str) -> Reading {
            let mut head = vec![];
            while !head.ends_with(b"\r\n\r\n") {
                head.push(from.read_u8().await.unwrap())
            }
            let head = String::from_utf8(head).unwrap();
            assert_eq!(head.contains(&format!("content-encoding: {coding}\r\n")), !coding.is_empty(), "{head}");
            let heard = Heard::default();
            let into: Box<dyn Write> = match coding {
                "gzip" => Box::new(GzDecoder::new(heard.clone())),
                "br" => Box::new(brotli::DecompressorWriter::new(heard.clone(), 4096)),
                _ => Box::new(heard.clone()),
            };
            Reading { from, heard, into }
        }
        async fn until(&mut self, what: &str) -> String {
            let mut bytes = [0; 4096];
            loop {
                let said = String::from_utf8(self.heard.0.lock().unwrap().clone()).unwrap();
                if said.contains(what) {
                    return said;
                }
                let n = timeout(Duration::from_secs(5), self.from.read(&mut bytes))
                    .await
                    .unwrap_or_else(|_| panic!("no {what} after {said}"))
                    .unwrap();
                assert!(n > 0, "it ended with no {what}: {said}");
                self.into.write_all(&bytes[..n]).unwrap();
                self.into.flush().unwrap();
            }
        }
    }

    #[tokio::test]
    async fn each_part_is_sent_when_it_is_ready_in_every_coding() {
        for coding in ["", "gzip", "br"] {
            let ((a, for_a), (b, for_b)) = (oneshot::channel::<()>(), oneshot::channel::<()>());
            let waits = Arc::new(Mutex::new(Some((for_a, for_b))));
            let all = surface().around(Router::new().route(
                "/",
                get(async move |ask: Ask| {
                    let (a, b) = waits.lock().unwrap().take().unwrap();
                    let after = |wait: oneshot::Receiver<()>, id| async move {
                        wait.await.unwrap();
                        drawn(id)
                    };
                    page(&ask, Document::default(), after(a, "a"), after(b, "b")).await
                }),
            ));
            let mut page = Reading::new(asked(all, coding).await, coding).await;
            let first = page.until("<p>after</p></main>").await;
            assert!(first.contains("a waits") && first.contains("b waits") && !first.contains("<template"), "{first}");
            b.send(()).unwrap();
            let second = page.until("</template>").await;
            assert!(second.contains("b came") && !second.contains("a came"), "{second}");
            a.send(()).unwrap();
            let last = page.until("</html>").await;
            assert!(last.contains("a came"), "{last}");
        }
    }

    #[tokio::test]
    async fn a_part_takes_the_place_its_name_holds() {
        let said = whole(app(Document::default(), async || drawn("a")), "/").await;
        let holds = "<?start name=\"part-0\"><section data-state=\"coming\" id=\"a\" data-from=\"/a?x=1&amp;y\"><section>a waits</section></section><?end>";
        let comes = "<template for=\"part-0\"><section data-own=\"/a?x=1&amp;y\" id=\"a\">a came</section></template>";
        assert!(said.contains(holds) && said.contains(comes) && said.ends_with(END_OF_PAGE), "{said}");
    }

    #[tokio::test(start_paused = true)]
    async fn a_part_that_fails_says_so_and_the_rest_of_the_page_comes() {
        type Fails = fn() -> Pin<Box<dyn Future<Output = Drawn> + Send>>;
        let fails: [Fails; 4] = [
            || Box::pin(async { Err(StatusCode::BAD_GATEWAY) }),
            || Box::pin(async { panic!("on purpose") }),
            || Box::pin(async { drawn("other") }),
            || Box::pin(std::future::pending()),
        ];
        for fail in fails {
            let said = whole(app(Document::default(), fail), "/").await;
            let failed = "<template for=\"part-0\"><section data-state=\"failed\" id=\"a\" data-from=\"/a?x=1&amp;y\"><section>a waits</section></section></template>";
            assert!(said.contains(failed) && said.contains("b came") && said.ends_with(END_OF_PAGE), "{said}");
        }
    }

    #[tokio::test]
    async fn a_patch_and_a_shared_page_leave_a_part_to_its_own_address() {
        for (d, address) in [(Document::default(), "/?_format=patch"), (Document::default().shared(), "/")] {
            let said = whole(app(d, async || panic!("nobody asked for it")), address).await;
            assert!(said.contains(PAGE) && !said.contains(" for=") && !said.contains("data-parts"), "{said}");
        }
    }

    #[tokio::test]
    async fn work_for_someone_who_has_gone_is_dropped() {
        let (held, dropped) = oneshot::channel::<()>();
        let held = Arc::new(Mutex::new(Some(held)));
        let all = app(Document::default(), move || {
            let held = held.lock().unwrap().take();
            async move {
                let _held = held;
                sleep(LONG).await;
                drawn("a")
            }
        });
        let mut page = Reading::new(asked(all, "br").await, "br").await;
        page.until("b came").await;
        drop(page);
        assert!(timeout(Duration::from_secs(5), dropped).await.expect("the work is dropped").is_err());
    }

    const END_OF_PAGE: &str = "</template><!----></body></html>";
}
