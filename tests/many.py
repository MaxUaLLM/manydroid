#!/usr/bin/env python3
# many.py <folder> <app.apk>: many devices at once, from outside, on Linux and on Windows. In the folder are manydroid, tinydroid and image, as in a package (tools/package.sh); the app is a
# released one, which is not debuggable: that of the tests is https://f-droid.org/packages/org.billthefarmer.editor/. It needs Python and nothing else. WINE=wine runs the Windows programs on Linux.
import base64, json, os, re, shutil, socket, struct, subprocess, sys, tempfile, time, urllib.error, urllib.request
at, apk = map(os.path.abspath, sys.argv[1:3]); wine = os.environ.get('WINE'); win = os.name == 'nt' or bool(wine); APP = 'org.billthefarmer.editor'
run = [wine] if wine else []; exe = lambda n: [*run, os.path.join(at, n + ('.exe' if win else ''))]
home = tempfile.mkdtemp(prefix='many-', dir=os.environ.get('MANY_TMP')); env = dict(os.environ, MANYDROID_HOME=home, TINYDROID_GL='cpu'); good = bad = 0; ui = None; extra = []
def ok(what, is_so, said=''):
    global good, bad
    if is_so: good += 1
    else: bad += 1; print(f'FAILED: {what}\n    {str(said)[-900:]}', flush=True)
def m(*a, code=0):
    # (Wine gives what it writes to on to every process that it starts, so a pipe would have no end there. On Windows it has to have one)
    with tempfile.TemporaryFile() if wine else open(os.devnull) as f:
        r = subprocess.run([*exe('manydroid'), *a], env=env, stdout=f if wine else subprocess.PIPE, stderr=subprocess.STDOUT, timeout=60, stdin=subprocess.DEVNULL)
        if wine: f.seek(0)
        s = (f.read() if wine else r.stdout).decode('utf-8', 'replace').replace('\r', '').strip()
    ok('manydroid ' + ' '.join(a), r.returncode == code, f'code {r.returncode}: {s}'); return s
def till(f, s=20):
    e = time.time() + s
    while time.time() < e:
        if x := f(): return x
        time.sleep(.2)
    return f()
def state(n): return next(d for d in tool('list_devices')['devices'] if d['name'] == n)
def http(path, v=None, raw=None, **head):
    r = urllib.request.Request(url + path, data=json.dumps(v).encode() if v is not None else raw, headers=head)
    try: a = urllib.request.urlopen(r, timeout=60)
    except urllib.error.HTTPError as e: a = e
    return a.status, a.read()
def tool(name, **a):
    v = json.loads(http('/mcp', dict(jsonrpc='2.0', id=1, method='tools/call', params=dict(name=name, arguments=a)))[1])['result']; t = v['content'][0]
    if v.get('isError'): return 'error: ' + t['text']
    try: return json.loads(t['text'])
    except (KeyError, ValueError): return t.get('text', t)
def size(p): b = base64.b64decode(p['data']); return struct.unpack('>II', b[16:24])
def engine(*a): p = subprocess.Popen([*exe('tinydroid'), '--sys', os.path.join(at, 'image'), '--serve', '0', '--no-stats', *a], cwd=home, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True); extra.append(p); return p
def end(p):
    if os.name == 'nt': subprocess.run(['taskkill', '/T', '/F', '/PID', str(p.pid)], capture_output=True)
    else: p.kill()
    p.wait()
try:
    # ---- the claim of a folder ----
    d = os.path.join(home, 'one'); a = engine('--data', d, '--no-adb'); ok('a device starts', 'http://localhost:' in a.stdout.readline())
    l = [engine('--data', x, '--no-adb') for x in (d, d + os.sep, os.path.join(home, '.', 'one'))]; r = [p.wait(20) for p in l]; ok('the same folder is taken, whatever it is called', r == [3] * 3, (r, [p.stdout.read() for p in l]))
    b = engine('--data', d + '2', '--no-adb'); ok('another folder is another device', 'http://localhost:' in b.stdout.readline()); ok('and the first one goes on', a.poll() is None)
    end(b)
    if not wine:
        end(a); a = engine('--data', d, '--no-adb'); ok('one that was killed makes room', 'http://localhost:' in a.stdout.readline()); end(a)
        for _ in range(3):
            l = [engine('--data', d + '3', '--no-adb') for _ in range(5)]; till(lambda: sum(p.poll() is None for p in l) == 1, 8); r = [p.poll() for p in l]; [end(p) for p in l if p.poll() is None]; ok('five at the same moment for one folder: one gets it', sorted(r, key=str) == [3] * 4 + [None], r)
    # ---- the command ----
    ok('no devices yet', 'no devices yet' in m('list')); m('new', '3', '--name', 'a', 'size=480x800', 'dpi=240'); m('new', '0', code=1); m('new', '1', 'size=big', code=1); m('new', '1', '--name', '../x', code=1)
    t = time.time(); m('start', 'all'); print(f'three devices start in {time.time() - t:.1f} s'); ok('all run', m('list').count(' runs ') == 3); m('start', 'a-1')
    s = m('install', apk, '--to', 'all'); ok('all have the app', s.count('installed') == 3, s); s = m('shell', 'all', 'pm list packages -3'); ok('and know it', s.count(APP) == 3, s)
    ok('a file that is no app', 'no app' in m('install', os.path.abspath(__file__), '--to', 'a-1', code=1)); m('open', 'a-1', 'no.such.app', code=1)
    # ---- the page, and an agent ----
    with socket.socket() as s: s.bind(('127.0.0.1', 0)); port = s.getsockname()[1]
    url = f'http://127.0.0.1:{port}'; ui = subprocess.Popen([*exe('manydroid'), 'ui', '--no-browser', '--port', str(port)], env=env, stdout=subprocess.DEVNULL)
    def there():
        try: return http('/')[0] == 200
        except OSError: return False
    ok('the page', till(there)); call = dict(tool='list_devices')
    for h in (dict(Origin='https://example.com'), dict(Host=f'example.com:{port}'), {'Sec-Fetch-Site': 'same-site'}, dict(Origin='null')): ok(f'not for others: {h}', http('/api/call', call, **h)[0] == 403)
    ok('but for its own page', http('/api/call', call, Origin=url)[0] == 200); ok('tools', len(json.loads(http('/mcp', dict(jsonrpc='2.0', id=1, method='tools/list'))[1])['result']['tools']) > 15)
    tool('open_app', devices='all', app=APP); see = lambda n: str(tool('read_screen', device=n)); ok('the app is open', till(lambda: 'Edit' in see('a-2')), see('a-2')); time.sleep(1); ok('tap by text', 'done' in str(tool('tap', devices='all', text='Edit'))); time.sleep(1)
    tool('tap', devices='all', x=240, y=400); tool('type_text', devices='a-1,a-2', text="it's a $HOME & more")
    ok('what one types, both have', all(till(lambda: "it's a $HOME & more" in see(n), 6) for n in ('a-1', 'a-2')), see('a-1')); ok('and the third has not', 'HOME' not in see('a-3'))
    c, p = http('/api/picture?device=a-1'); ok('a picture', c == 200 and p[:4] == b'\x89PNG' and p[16:24] == bytes([0, 0, 1, 224, 0, 0, 3, 32]), p[:40])
    c, p = http(f'/api/install?devices=a-1,a-3&name=app.apk', raw=open(apk, 'rb').read()); ok('a file from the page', c == 200 and all(x['error'] is None for x in json.loads(p)['results']), p); ok('nothing of it stays', not os.listdir(os.path.join(home, 'uploads')))
    # ---- copies ----
    ok('a file on the device', 'before' in str(tool('shell', devices='a-1', command='echo before > /sdcard/x; cat /sdcard/x'))); word = lambda n: str(tool('shell', devices=n, command='cat /sdcard/x')).split()[-1]
    m('snapshot', 'a-1', 'save', 's'); tool('shell', devices='a-1', command='echo after > /sdcard/x'); ok('changed', word('a-1') == 'after'); m('snapshot', 'a-1', 'restore', 's'); ok('back at the snapshot, and running', word('a-1') == 'before')
    m('template', 'a-1', 'base'); m('new', '2', '--from', 'base', '--name', 'b'); m('clone', 'a-1', '1', '--name', 'c'); m('start', 'b-*,c-1'); ok('copies have what the first one had', [word(n) for n in ('b-1', 'b-2', 'c-1')] == ['before'] * 3); s = str(tool('list_apps', device='b-2')); ok('and its app', APP in s, s)
    tool('shell', devices='b-1', command='echo own > /sdcard/x'); ok('each has data of its own', word('b-2') == 'before' and word('a-1') == 'before')
    # commands that come while the device goes over to another app
    bad_ones = []
    for i in range(24):
        tool('open_app', devices='a-1,b-1', app=APP) if i % 2 else tool('press_key', devices='a-1,b-1', key='home'); r = str(tool('shell', devices='a-1,b-1', command=f'echo {i} > /sdcard/n; cat /sdcard/n'))
        if r != f'a-1: {i}\nb-1: {i}': bad_ones.append(r)
    ok('no command is lost while the app changes', not bad_ones, bad_ones)
    # ---- for games ----
    r = m('new', '1', '--name', 'play', 'size=480x800', 'game=on', 'landscape=true', 'keys=moba'); m('start', 'play-1'); tool('install_app', devices='play-1', file=apk); tool('open_app', devices='play-1', app=APP); time.sleep(1)
    r = str(tool('shell', devices='play-1', command='getprop ro.config.low_ram; getprop dalvik.vm.heapsize; getprop tinydroid.keymap')); ok('mode for games, for an app that is none', all(x in r for x in ('false', '1024m', 'moba')), r)
    p = tool('screenshot', device='play-1'); ok('always landscape', size(p) == (800, 480), size(p))
    r = str(tool('shell', devices='a-1', command='getprop ro.config.low_ram; getprop dalvik.vm.heapsize')); ok('the others stay small', 'true' in r and '64m' in r, r); m('delete', 'play-1', '--yes')
    # ---- one that falls over ----
    if not wine:
        m('set', 'a-2', 'restart=true'); pid = json.load(open(os.path.join(home, 'devices', 'a-2', 'run.json')))['pid']
        subprocess.run(['taskkill', '/T', '/F', '/PID', str(pid)], capture_output=True) if win else os.kill(pid, 9)
        ok('it is started again', till(lambda: state('a-2')['running'] and json.load(open(os.path.join(home, 'devices', 'a-2', 'run.json')))['pid'] != pid, 25), state('a-2'))
    # (the manager alone, not what it has started)
    ui.kill(); ui.wait(); s = m('list'); ok('devices go on without the page', s.count(' runs ') == 6, s)
    m('stop', 'all'); ok('all are off', ' runs ' not in m('list')); m('delete', 'a-*', '--yes'); s = m('list'); ok('those are gone', 'a-1' not in s and 'b-1' in s, s)
finally:
    if ui and ui.poll() is None: end(ui)
    subprocess.run([*exe('manydroid'), 'stop', 'all'], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); [end(p) for p in extra if p.poll() is None]
    for _ in range(20):
        shutil.rmtree(home, ignore_errors=True)
        if not os.path.exists(home): break
        time.sleep(.3)
print(f'many: {good} ok, {bad} failed'); sys.exit(bad > 0)
