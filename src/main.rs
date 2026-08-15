#![allow(non_upper_case_globals)]

mod cipher;
mod tables;
mod utils;

use cipher::MakComb;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const STYLE: &str = include_str!("../static/style.css");

const BG: &str = r#"<script src="https://cdnjs.cloudflare.com/ajax/libs/three.js/r128/three.min.js"></script>
<script src="https://cdnjs.cloudflare.com/ajax/libs/gsap/3.12.5/gsap.min.js"></script>
<script>
(function(){
  if(typeof THREE==='undefined') return;
  var canvas=document.getElementById('bg'); if(!canvas) return;
  var renderer;
  try{ renderer=new THREE.WebGLRenderer({canvas:canvas,alpha:true,antialias:true}); }catch(e){ return; }
  renderer.setPixelRatio(Math.min(window.devicePixelRatio||1,2));
  var scene=new THREE.Scene();
  scene.fog=new THREE.FogExp2(0x030b07,0.036);
  var camera=new THREE.PerspectiveCamera(60,window.innerWidth/window.innerHeight,0.1,220);
  camera.position.z=36;
  scene.add(new THREE.AmbientLight(0x143a26,0.55));
  var p1=new THREE.PointLight(0x2ea86a,0.95,240); p1.position.set(24,22,34); scene.add(p1);
  var p2=new THREE.PointLight(0x14724a,0.7,240); p2.position.set(-28,-12,22); scene.add(p2);
  var group=new THREE.Group(); scene.add(group);
  var geoms=[new THREE.IcosahedronGeometry(2,0),new THREE.OctahedronGeometry(2,0),new THREE.BoxGeometry(2.4,2.4,2.4)];
  var greens=[0x2ea86a,0x1f8f52,0x3bbd7e,0x14724a,0x6f9a3c];
  var shards=[];
  for(var i=0;i<44;i++){
    var col=greens[i%greens.length];
    var mat=new THREE.MeshStandardMaterial({color:col,emissive:col,emissiveIntensity:0.18,metalness:0.3,roughness:0.55,wireframe:(i%2===0)});
    var m=new THREE.Mesh(geoms[i%geoms.length],mat);
    m.position.set((Math.random()-0.5)*76,(Math.random()-0.5)*54,(Math.random()-0.5)*54);
    var s=0.5+Math.random()*1.5; m.scale.set(s,s,s);
    m.userData={rx:(Math.random()-0.5)*0.012,ry:(Math.random()-0.5)*0.012,fy:0.2+Math.random()*0.5,ph:Math.random()*6.28};
    group.add(m); shards.push(m);
  }
  var pc=620,pg=new THREE.BufferGeometry(),pos=new Float32Array(pc*3);
  for(var j=0;j<pc*3;j++) pos[j]=(Math.random()-0.5)*150;
  pg.setAttribute('position',new THREE.BufferAttribute(pos,3));
  var points=new THREE.Points(pg,new THREE.PointsMaterial({color:0x2ea86a,size:0.32,transparent:true,opacity:0.45}));
  scene.add(points);
  var mx=0,my=0;
  window.addEventListener('mousemove',function(e){mx=e.clientX/window.innerWidth-0.5;my=e.clientY/window.innerHeight-0.5;});
  if(typeof gsap!=='undefined'){
    gsap.to(p1,{intensity:1.5,duration:3.4,yoyo:true,repeat:-1,ease:'sine.inOut'});
    gsap.fromTo(group.scale,{x:0.55,y:0.55,z:0.55},{x:1,y:1,z:1,duration:2.4,ease:'power2.out'});
  }
  var t=0;
  function animate(){
    requestAnimationFrame(animate);
    t+=0.01; group.rotation.y+=0.0016; group.rotation.x+=0.0006;
    for(var k=0;k<shards.length;k++){var q=shards[k];q.rotation.x+=q.userData.rx;q.rotation.y+=q.userData.ry;q.position.y+=Math.sin(t*q.userData.fy+q.userData.ph)*0.01;}
    points.rotation.y-=0.0007;
    camera.position.x+=(mx*12-camera.position.x)*0.03;
    camera.position.y+=(-my*9-camera.position.y)*0.03;
    camera.lookAt(0,0,0);
    renderer.render(scene,camera);
  }
  function resize(){camera.aspect=window.innerWidth/window.innerHeight;camera.updateProjectionMatrix();renderer.setSize(window.innerWidth,window.innerHeight);}
  window.addEventListener('resize',resize); resize(); animate();
})();
</script>"#;

const FX: &str = r#"<script>
function mcCopy(b){
  var box=b.closest('.result'); if(!box) return;
  var v=box.querySelector('.viewer'); if(!v) return;
  var txt=v.innerText;
  function ok(){ if(!b.getAttribute('data-l')) b.setAttribute('data-l',b.innerHTML);
    b.textContent='✓ Copied'; b.classList.add('ok');
    setTimeout(function(){ b.innerHTML=b.getAttribute('data-l'); b.classList.remove('ok'); },1200); }
  if(navigator.clipboard&&navigator.clipboard.writeText){ navigator.clipboard.writeText(txt).then(ok,function(){mcLegacy(txt,ok);}); }
  else { mcLegacy(txt,ok); }
}
function mcLegacy(txt,ok){ try{ var ta=document.createElement('textarea'); ta.value=txt;
  ta.style.position='fixed'; ta.style.left='-9999px'; document.body.appendChild(ta);
  ta.focus(); ta.select(); document.execCommand('copy'); document.body.removeChild(ta); ok(); }catch(e){} }
(function(){
  var pool=['🧙','🧝','🐉','🦇','⚔️','🗡️','👺','👻','🐲','🧟','🔮','🏹','🐺','🦉'];
  var used={},chosen=[],guard=0;
  while(chosen.length<3&&guard++<200){ var e=pool[Math.floor(Math.random()*pool.length)]; if(!used[e]){used[e]=1;chosen.push(e);} }
  var W=function(){return window.innerWidth;},H=function(){return window.innerHeight;};
  var sprites=[];
  for(var i=0;i<chosen.length;i++){
    var el=document.createElement('div'); el.className='rpg'; el.textContent=chosen[i]; document.body.appendChild(el);
    sprites.push({el:el,x:Math.random()*W(),y:120+Math.random()*Math.max(120,H()-280),
      vx:(Math.random()<0.5?-1:1)*(0.45+Math.random()*0.9),vy:(Math.random()<0.5?-1:1)*(0.25+Math.random()*0.5),
      ph:Math.random()*6.28,sp:0.04+Math.random()*0.04});
  }
  var t=0;
  function step(){ t+=1;
    for(var i=0;i<sprites.length;i++){ var s=sprites[i];
      s.x+=s.vx; s.y+=s.vy;
      if(s.x<-50) s.x=W()+50; if(s.x>W()+50) s.x=-50;
      if(s.y<95){ s.y=95; s.vy=Math.abs(s.vy); } if(s.y>H()-70){ s.y=H()-70; s.vy=-Math.abs(s.vy); }
      var bob=Math.sin(t*s.sp+s.ph)*7, fl=s.vx<0?-1:1;
      s.el.style.transform='translate('+s.x.toFixed(1)+'px,'+(s.y+bob).toFixed(1)+'px) scaleX('+fl+')';
    }
    requestAnimationFrame(step);
  }
  step();
})();
(function(){
  var main=document.querySelector('.content');
  if(!main||!window.fetch||!window.DOMParser||!(window.history&&history.pushState)) return;
  function setActive(path){ document.querySelectorAll('.sidebar a').forEach(function(a){ a.classList.toggle('active',a.getAttribute('href')===path); }); }
  function bindForms(){
    main.querySelectorAll('form[action="/encrypt"],form[action="/decrypt"]').forEach(function(f){
      f.addEventListener('submit',function(e){
        e.preventDefault();
        var btn=f.querySelector('button[type="submit"]'), ol=btn?btn.textContent:'';
        if(btn){ btn.disabled=true; btn.textContent='CASTING…'; }
        var body=new URLSearchParams(new FormData(f)).toString();
        fetch(f.getAttribute('action'),{method:'POST',headers:{'Content-Type':'application/x-www-form-urlencoded'},body:body})
          .then(function(r){return r.text();}).then(function(html){
            var d=new DOMParser().parseFromString(html,'text/html');
            var res=d.querySelector('.result')||d.querySelector('.notice.err');
            var old=main.querySelector('.result, .notice.err'); if(old) old.remove();
            if(res) main.appendChild(res);
          }).catch(function(){}).then(function(){ if(btn){ btn.disabled=false; btn.textContent=ol; } });
      });
    });
  }
  function nav(url){
    fetch(url).then(function(r){return r.text();}).then(function(html){
      var d=new DOMParser().parseFromString(html,'text/html');
      var nc=d.querySelector('.content'); if(!nc){ location.assign(url); return; }
      main.innerHTML=nc.innerHTML;
      var ti=d.querySelector('title'); if(ti) document.title=ti.textContent;
      setActive(new URL(url,location.href).pathname); bindForms();
    }).catch(function(){ location.assign(url); });
  }
  document.querySelectorAll('.sidebar a').forEach(function(a){
    a.addEventListener('click',function(e){
      if(e.metaKey||e.ctrlKey||e.shiftKey||e.button) return;
      e.preventDefault(); var href=a.getAttribute('href');
      if(location.pathname!==href) history.pushState({},'',href);
      nav(href);
    });
  });
  window.addEventListener('popstate',function(){ nav(location.pathname); });
  bindForms();
})();
</script>"#;

struct App {
    cipher: MakComb,
    flag: String,
    flag_iv: [u8; 16],
    enc: AtomicU64,
    dec: AtomicU64,
}

fn main() {
    let key = load_key();
    let cipher = MakComb::new(&key);
    let flag = load_flag();
    let flag_iv = rand16();
    let app = Arc::new(App {
        cipher,
        flag,
        flag_iv,
        enc: AtomicU64::new(0),
        dec: AtomicU64::new(0),
    });

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(5000);
    let listener = TcpListener::bind(("0.0.0.0", port)).expect("bind");
    println!("makcomb lab listening on :{port}");

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                let app = app.clone();
                let _ = thread::Builder::new()
                    .stack_size(256 * 1024)
                    .spawn(move || {
                        let _ = handle(s, &app);
                    });
            }
            Err(_) => continue,
        }
    }
}

fn load_key() -> [u8; 16] {
    if let Ok(h) = std::env::var("KEY") {
        if let Some(k) = hex_to_bytes(h.trim()) {
            if k.len() == 16 {
                let mut key = [0u8; 16];
                key.copy_from_slice(&k);
                return key;
            }
        }
    }
    let mut key = [0u8; 16];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        if f.read_exact(&mut key).is_ok() {
            return key;
        }
    }
    key.copy_from_slice(b"MakCombFallback0");
    key
}

fn load_flag() -> String {
    std::fs::read_to_string("flag.txt")
        .unwrap_or_else(|_| "polriCTF26{placeholder_flag}".into())
        .trim()
        .to_string()
}

fn rand16() -> [u8; 16] {
    let mut b = [0u8; 16];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        let _ = f.read_exact(&mut b);
    }
    b
}

struct Req {
    method: String,
    path: String,
    #[allow(dead_code)]
    query: String,
    body: String,
}

fn handle(stream: TcpStream, app: &App) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(15)));

    let req = match read_request(&stream) {
        Some(r) => r,
        None => return Ok(()),
    };

    let (status, ctype, body) = route(&req, app);
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let mut w = &stream;
    w.write_all(resp.as_bytes())?;
    w.write_all(&body)?;
    w.flush()
}

fn read_request(stream: &TcpStream) -> Option<Req> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    if reader.read_line(&mut line).ok()? == 0 {
        return None;
    }
    let mut it = line.trim_end().split_whitespace();
    let method = it.next()?.to_string();
    let target = it.next()?.to_string();
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };

    let mut content_length = 0usize;
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).ok()? == 0 {
            break;
        }
        if h == "\r\n" || h == "\n" {
            break;
        }
        let lower = h.to_ascii_lowercase();
        if let Some(v) = lower.strip_prefix("content-length:") {
            content_length = v.trim().parse().unwrap_or(0);
        }
    }
    content_length = content_length.min(1 << 20);
    let mut body = vec![0u8; content_length];
    reader.read_exact(&mut body).ok()?;

    Some(Req {
        method,
        path,
        query,
        body: String::from_utf8_lossy(&body).to_string(),
    })
}

fn route(req: &Req, app: &App) -> (&'static str, &'static str, Vec<u8>) {
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => html(page_summary(app)),
        ("GET", "/style.css") => ("200 OK", "text/css; charset=utf-8", STYLE.as_bytes().to_vec()),
        ("GET", "/encrypt") => html(page_encrypt(None)),
        ("POST", "/encrypt") => html(page_encrypt(Some(do_encrypt(&req.body, app)))),
        ("GET", "/decrypt") => html(page_decrypt(None)),
        ("POST", "/decrypt") => html(page_decrypt(Some(do_decrypt(&req.body, app)))),
        ("GET", "/flag") => html(page_flag(app)),
        _ => (
            "404 Not Found",
            "text/html; charset=utf-8",
            page_shell("Not found", "summary", "<h1>404</h1><p class=\"sub\">no such page.</p>").into_bytes(),
        ),
    }
}

fn html(s: String) -> (&'static str, &'static str, Vec<u8>) {
    ("200 OK", "text/html; charset=utf-8", s.into_bytes())
}

fn flag_match_pct(pt: &[u8], flag: &[u8]) -> u32 {
    if flag.is_empty() {
        return 0;
    }
    let n = pt.len().min(flag.len());
    let mut same = 0usize;
    for i in 0..n {
        if pt[i] == flag[i] {
            same += 1;
        }
    }
    (same * 100 / flag.len()) as u32
}

fn do_encrypt(body: &str, app: &App) -> String {
    let form = parse_form(body);
    let pt = form.get("pt").cloned().unwrap_or_default();
    let hexmode = form.get("mode").map(|m| m == "hex").unwrap_or(false);
    let data = if hexmode {
        match hex_to_bytes(pt.trim()) {
            Some(d) => d,
            None => return notice_err("plaintext is not valid hex"),
        }
    } else {
        pt.into_bytes()
    };
    let iv = rand16();
    let ct = app.cipher.encrypt_cbm(&iv, &data);
    app.enc.fetch_add(1, Ordering::Relaxed);
    result_box("ciphertext (hex)", &bytes_to_hex(&ct))
}

fn do_decrypt(body: &str, app: &App) -> String {
    let form = parse_form(body);
    let ct = form.get("ct").cloned().unwrap_or_default();
    let hexout = form.get("mode").map(|m| m == "hex").unwrap_or(false);
    let raw = match hex_to_bytes(ct.trim()) {
        Some(d) => d,
        None => return notice_err("ciphertext is not valid hex"),
    };
    match app.cipher.decrypt_cbm(&raw) {
        Ok(pt) => {
            if flag_match_pct(&pt, app.flag.as_bytes()) > 60 {
                return notice_err("did you wanna hack me? but you reach 60% limit");
            }
            app.dec.fetch_add(1, Ordering::Relaxed);
            if hexout {
                result_box("plaintext (hex)", &bytes_to_hex(&pt))
            } else {
                result_box("plaintext (utf-8)", &esc(&String::from_utf8_lossy(&pt)))
            }
        }
        Err(e) => notice_err(e),
    }
}

fn page_shell(title: &str, active: &str, inner: &str) -> String {
    let link = |href: &str, id: &str, label: &str| {
        let cls = if active == id { "active" } else { "" };
        format!("<a href=\"{href}\" class=\"{cls}\">{label}</a>")
    };
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<title>{title} · MakComb Lab</title><link rel=\"stylesheet\" href=\"/style.css\"></head><body>\
<canvas id=\"bg\"></canvas>\
<div class=\"topbar\"><div class=\"brand\"><span class=\"badge\">MC</span>\
<div>MakComb Lab<small>arcane cipher grimoire · jilid 2</small></div></div>\
<div class=\"topnav\"><span class=\"who\">key: <b>server-side</b> <span class=\"pill\">sealed</span></span></div></div>\
<div class=\"layout\"><nav class=\"sidebar\"><h4>Grimoire</h4>{}{}{}{}</nav>\
<div class=\"content\">{inner}</div></div>\
<div class=\"foot\">MakComb Lab · the vault keeps its secrets · thy bytes, our key</div>\
{}{}</body></html>",
        link("/", "summary", "Summary"),
        link("/encrypt", "encrypt", "Encrypt"),
        link("/decrypt", "decrypt", "Decrypt"),
        link("/flag", "flag", "Encrypted Flag"),
        BG,
        FX,
    )
}

fn page_summary(app: &App) -> String {
    let enc = app.enc.load(Ordering::Relaxed);
    let dec = app.dec.load(Ordering::Relaxed);
    let total = enc + dec;
    let inner = format!(
        "<h1>Summary</h1>\
<p class=\"sub\">the arcane ledger &mdash; every incantation cast upon this instance.</p>\
<div class=\"cards\" style=\"margin-bottom:22px\">\
<div class=\"stat\"><div class=\"n\">{enc}</div><div class=\"l\">Encryptions cast</div></div>\
<div class=\"stat\"><div class=\"n\">{dec}</div><div class=\"l\">Decryptions cast</div></div>\
<div class=\"stat\"><div class=\"n\">{total}</div><div class=\"l\">Total spells</div></div></div>\
<div class=\"cards\">\
<a class=\"card\" href=\"/encrypt\" style=\"text-decoration:none;color:inherit;display:block\"><h3>&#9670; Encrypt</h3><p>offer plaintext, receive ciphertext (hex).</p></a>\
<a class=\"card\" href=\"/decrypt\" style=\"text-decoration:none;color:inherit;display:block\"><h3>&#9670; Decrypt</h3><p>offer ciphertext, receive the raw runes back.</p></a>\
<a class=\"card\" href=\"/flag\" style=\"text-decoration:none;color:inherit;display:block\"><h3>&#9670; Encrypted Flag</h3><p>the sealed flag, bound under the server's key.</p></a></div>",
    );
    page_shell("Summary", "summary", &inner)
}

fn page_encrypt(result: Option<String>) -> String {
    let inner = format!(
        "<h1>Encrypt</h1><p class=\"sub\">MakComb-encrypt your bytes under the server key.</p>\
<form method=\"post\" action=\"/encrypt\">\
<label class=\"sub\" style=\"display:block;margin-bottom:6px\">PLAINTEXT</label>\
<textarea name=\"pt\" rows=\"5\" placeholder=\"type text here...\" class=\"field\"></textarea>\
<label class=\"chk\"><input type=\"checkbox\" name=\"mode\" value=\"hex\"> input is hex</label>\
<button class=\"btn-primary\" type=\"submit\">Encrypt</button></form>{}",
        result.unwrap_or_default()
    );
    page_shell("Encrypt", "encrypt", &inner)
}

fn page_decrypt(result: Option<String>) -> String {
    let inner = format!(
        "<h1>Decrypt</h1><p class=\"sub\">MakComb-decrypt a hex ciphertext.</p>\
<form method=\"post\" action=\"/decrypt\">\
<label class=\"sub\" style=\"display:block;margin-bottom:6px\">CIPHERTEXT (hex)</label>\
<textarea name=\"ct\" rows=\"5\" placeholder=\"deadbeef...\" class=\"field\"></textarea>\
<label class=\"chk\"><input type=\"checkbox\" name=\"mode\" value=\"hex\"> show plaintext as hex</label>\
<button class=\"btn-primary\" type=\"submit\">Decrypt</button></form>{}",
        result.unwrap_or_default()
    );
    page_shell("Decrypt", "decrypt", &inner)
}

fn page_flag(app: &App) -> String {
    let ct = app.cipher.encrypt_cbm(&app.flag_iv, app.flag.as_bytes());
    let inner = format!(
        "<h1>Encrypted flag</h1><p class=\"sub\">the flag, MakComb-encrypted under this instance's key.</p>\
{}\
<p class=\"sub\" style=\"margin-top:16px\">same cipher and block mode as the /encrypt and /decrypt oracles. \
recover the plaintext and you've got the flag.</p>",
        result_box("flag ciphertext (hex)", &bytes_to_hex(&ct))
    );
    page_shell("Encrypted Flag", "flag", &inner)
}

fn result_box(label: &str, value: &str) -> String {
    format!(
        "<div class=\"result\"><div class=\"result-head\">\
<label class=\"sub\">{}</label>\
<button class=\"btn-copy\" type=\"button\" onclick=\"mcCopy(this)\">&#10697; Copy</button>\
</div><div class=\"viewer\">{}</div></div>",
        esc(label),
        value
    )
}

fn notice_err(msg: &str) -> String {
    format!("<div class=\"notice err\" style=\"margin-top:20px\">{}</div>", esc(msg))
}

fn parse_form(body: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for pair in body.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = match pair.split_once('=') {
            Some((k, v)) => (k, v),
            None => (pair, ""),
        };
        map.insert(url_decode(k), url_decode(v));
    }
    map
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hi = hex_val(bytes[i + 1]);
                let lo = hex_val(bytes[i + 2]);
                match (hi, lo) {
                    (Some(h), Some(l)) => {
                        out.push((h << 4) | l);
                        i += 3;
                    }
                    _ => {
                        out.push(b'%');
                        i += 1;
                    }
                }
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

fn hex_to_bytes(s: &str) -> Option<Vec<u8>> {
    let clean: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(clean.len() / 2);
    for pair in clean.chunks(2) {
        let hi = hex_val(pair[0])?;
        let lo = hex_val(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Some(out)
}

fn bytes_to_hex(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 2);
    for byte in b {
        s.push_str(&format!("{byte:02x}"));
    }
    s
}

fn esc(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&#39;".to_string(),
            c => c.to_string(),
        })
        .collect()
}
