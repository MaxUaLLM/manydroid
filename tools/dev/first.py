#!/usr/bin/env python3
"""first.py <tinydroid> <image>: start a device once and look at it, so that it works out what is known about the classes of the image, and put that into the image.
Without it every device does so for itself (core/src/loader.rs, facts.rs)."""
import glob, os, re, shutil, socket, subprocess, sys, tempfile, time
prog, image = sys.argv[1:]
d = tempfile.mkdtemp(); log = open(d + '/log', 'w+')
p = subprocess.Popen([prog, '--sys', image, '--data', d + '/data', '--serve', '0', '--no-stats'], stdout=log, stderr=log)
try:
    end = time.time() + 90; port = None
    while not port and time.time() < end:
        time.sleep(.1); m = re.search(r'http://localhost:(\d+)/', open(d + '/log').read()); port = m and int(m[1])
    # it draws only while somebody looks
    s = socket.create_connection(('127.0.0.1', port)); s.settimeout(1)
    s.sendall(f'GET /ws HTTP/1.1\r\nHost: localhost:{port}\r\nOrigin: http://localhost:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: AAAAAAAAAAAAAAAAAAAAAA==\r\n\r\n'.encode())
    facts = []
    while not facts and time.time() < end:
        try: s.recv(1 << 16)
        except socket.timeout: pass
        facts = glob.glob(d + '/data/data/cache/facts-*.idx')
    big = max(facts, key=os.path.getsize, default=None)
    if not big: sys.exit('no facts after 90 seconds:\n' + open(d + '/log').read()[-2000:])
finally: p.kill(); p.wait()
to = image + '/system/framework/'
for f in glob.glob(to + '*.idx'): os.remove(f)
for f in (big, big.replace('facts-', 'classes-')): shutil.copyfile(f, to + os.path.basename(f)); print(os.path.basename(f), os.path.getsize(f))
shutil.rmtree(d)
