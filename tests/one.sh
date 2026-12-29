#!/bin/bash
# one.sh: the version for browsers has one device, and a second tab waits until the first one is closed; with the browser that is on this computer. Devices of the other versions are tried by
# tests/many.py. O (logs)
cd "$(dirname "$0")/.."; T=$(mktemp -d); O=$(realpath -m "${O:-target/one}"); N=0; F=0
trap 'rm -rf "$T"' EXIT; mkdir -p "$O"; rm -f "$O"/*.log
ok() { if eval "$2"; then N=$((N + 1)); else F=$((F + 1)); echo "FAILED: $1${3:+: $(tail -3 "$3" 2> /dev/null | tr '\r\n' '  ' | cut -c1-300)}"; fi; }
# two tabs, and one from an address without protection. The page asks the web server for a file as soon as it is the device: that shows who goes on, and when
t_web() {
  local c=${TINYDROID_BROWSER:-$(command -v google-chrome-stable google-chrome chromium chromium-browser microsoft-edge brave-browser | head -1)}; [ -n "$c" ] || { echo "no browser here: two tabs are not tried"; return; }
  ok "a second tab waits until the first one is closed" "timeout 40 python3 - '$c' $T > $O/web.log 2>&1" $O/web.log <<'END'
import http.server, socketserver, subprocess, sys, threading
c, t = sys.argv[1:]; seen, end = [], threading.Event()
PAGE = '''<!doctype html><script>
const wait = ms => new Promise(r => setTimeout(r, ms)), tab = u => { const f = document.createElement('iframe'); f.src = u; document.body.append(f); return f; }, says = f => f.contentDocument.getElementById('w1').textContent;
onload = async () => {
  tab('http://tinydroid.test:' + location.port + '/index.html'); const a = tab('index.html'); await wait(1500);
  const b = tab('index.html'); await wait(1500); await fetch('two' + (says(b) && says(b) !== says(a) ? '' : '-silent')); a.remove(); await wait(20000); await fetch('end');
};
</script><body>'''
class H(http.server.SimpleHTTPRequestHandler):
    def __init__(s, *a): super().__init__(*a, directory='web/www')
    def do_GET(s):
        p = s.path.split('?')[0][1:]
        if p in ('x.pack', 'two', 'two-silent', 'end'): seen.append(p + ('' if '127.0.0.1' in s.headers['Host'] else ' without protection'))
        if p == 'end' or seen.count('x.pack') > 1: end.set()
        b = {'': PAGE, 'packs.json': '{"apps": {}, "packs": [{"file": "x.pack", "size": 1}]}', 'two': '', 'two-silent': '', 'end': ''}.get(p)
        if b is None: return super().do_GET() if p in ('index.html', 'device.js') else s.send_error(404)
        s.send_response(200); s.send_header('Content-Type', 'text/html' if p == '' else 'application/json'); s.send_header('Content-Length', str(len(b))); s.end_headers(); s.wfile.write(b.encode())
    def log_message(s, *a): pass
class S(socketserver.ThreadingMixIn, http.server.HTTPServer): daemon_threads = True
w = S(('127.0.0.1', 0), H); threading.Thread(target=w.serve_forever, daemon=True).start()
p = subprocess.Popen([c, '--headless=new', '--no-sandbox', '--disable-gpu', '--no-first-run', f'--user-data-dir={t}/chrome', '--host-resolver-rules=MAP tinydroid.test 127.0.0.1', f'http://127.0.0.1:{w.server_port}/'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
end.wait(35); p.kill(); p.wait(); print(seen); sys.exit(seen != ['x.pack', 'two', 'x.pack'])
END
}

t_web; echo "one: $N ok, $F failed"; [ $F = 0 ]
