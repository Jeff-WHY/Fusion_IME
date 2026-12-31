"""Synthetic host only. One trusted test controller, two logical connections."""
import os
import queue
import struct
import subprocess
import sys
import threading
import time
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
EXE = HERE / 'target/release' / ('engine.exe' if os.name == 'nt' else 'engine')
PUBLIC = '--public' in sys.argv
BENCH = '--bench' in sys.argv


def read_stream(src, results):
    try:
        while True:
            header = src.read(4)
            if len(header) != 4:
                return
            length, = struct.unpack('<I', header)
            if not 0 < length <= 65536:
                return
            data = src.read(length)
            if len(data) != length:
                return
            results.put(data.decode().split('\t'))
    finally:
        results.put(None)


class Host:
    def __init__(self, *args):
        self.proc = subprocess.Popen([EXE, *(args or ['--fixture'])], stdin=-1, stdout=-1,
                                     env=dict(os.environ, KEYBOARD_NO_ASPELL='1'))
        self.results = queue.Queue(2)
        self.reader = threading.Thread(target=read_stream, args=(self.proc.stdout, self.results), daemon=True)
        self.reader.start()
        self.request = self.epoch = 0
        self.focused = None
        self.edit = None
        self.document = {}

    def close(self):
        self.proc.kill()
        self.proc.wait(timeout=2)
        self.proc.stdin.close()
        self.reader.join(2)
        self.proc.stdout.close()

    def send(self, *fields, timeout=2):
        data = '\t'.join(map(str, fields)).encode()
        self.proc.stdin.write(struct.pack('<I', len(data))+data)
        self.proc.stdin.flush()
        result = self.results.get(timeout=timeout)
        if result is None:
            raise EOFError
        return result

    def hello(self, client=1):
        r = self.send('Hello', client, 1, 9, 'shift-v2', timeout=30)
        assert r == ['Ready', str(client), '1', '0', 'shift-v2', r[5], '1']
        self.gen = r[5]

    def focus(self, client=1):
        self.epoch += 1
        self.edit = None
        self.focused = (client, self.gen, self.epoch+100, self.epoch)
        self.document[self.epoch] = ''
        assert self.call('Focus')[0] == 'Ok'

    def call(self, op, *args, owner=None):
        self.request += 1
        self.tag = list(map(str, (*(owner or self.focused), self.request, 1)))
        deadline = time.monotonic() + .05
        result = self.send(op, *self.tag, *args)
        assert result == ['Reject'] or result[1:7] == self.tag
        if result[0] == 'Ok' and op in ('Aborted','Cancel','Blur','Close','Reset'):
            self.edit = None
        if result[0] == 'Frame':
            assert result[13] == result[14] == str(self.request)
            self.language = result.pop()
            assert self.language in ("ZH","EN")
            assert len(result) <= 26 and len(result) % 2 == 0
            self.edit = list(self.tag)
            self.deadline = deadline
        return result

    def apply(self, r, lost=False):
        if r[0] != 'Frame' or r[1:7] != self.edit:
            return False
        self.edit = None  # retire before callbacks, including unknown write outcome
        if time.monotonic() >= self.deadline:
            self.call('Aborted',r[14])
            return False
        self.document[self.epoch] += r[15]
        if not lost:
            assert self.call('Applied', r[14])[0] == 'Ok'
        return True

    def type(self, *keys):
        for k in keys:
            r = self.call('Key', k)
            assert self.apply(r)
            if r[7] == 'pass':
                self.document[self.epoch] += {'Space':' ', 'Tab':'\t'}.get(k,k)
        return r


class Tests(unittest.TestCase):
    def launch(self, *args):
        h = Host(*args)
        self.addCleanup(h.close)
        return h

    def start(self, *args):
        h = self.launch(*args)
        h.hello()
        h.focus()
        return h

    def test_vertical(self):
        h = self.start()
        r = h.type('a','b')
        self.assertEqual((r[8], r[9], r[17]), ('ab','2','明'))
        r = h.type('Space')
        self.assertFalse(h.apply(r))
        h.type('a','b','Esc')
        self.assertEqual(h.document[1], '明')
        h.type(*'STM32')
        self.assertEqual(h.document[1], '明STM32')
        h.type(*'STM60,GPIO_PIN', 'Space')
        self.assertEqual(h.document[1], '明STM32STM60,GPIO_PIN ')
        self.assertEqual(h.type(*'anmk')[17], '𨳨')
        self.assertEqual(len(h.type('Space')[15].encode('utf-16-le')), 4)

    def test_lease(self):
        h = self.start()
        h.hello(2)
        old = h.focused
        h.type('a','b')
        stale = h.call('Key','Space')
        h.focus(2)
        self.assertFalse(h.apply(stale))
        h.type('a')
        for op in ['Blur','Reset','Focus']:
            self.assertEqual(h.call(op,owner=old), ['Reject'])
        self.assertEqual(h.call('Applied',stale[14],owner=old), ['Reject'])
        self.assertEqual(h.type('b','Space')[15], '明')
        h.focus()
        self.assertEqual(h.type('Space')[7], 'pass')

    def test_lost_ack_and_abort(self):
        h = self.start()
        h.type('a','b')
        r = h.call('Key','Space')
        self.assertTrue(h.apply(r, lost=True))
        self.assertEqual(h.send('Key', *r[1:7], 'Space'), ['Reject'])
        self.assertEqual(h.call('Key','Space'), ['Reject'])
        time.sleep(.32)
        self.assertEqual(h.call('Applied',r[14]), ['Reject'])
        self.assertEqual(h.document[1], '明')
        h.focus()
        r = h.call('Key','a')
        self.assertEqual(h.call('Aborted',r[14])[0], 'Ok')
        self.assertFalse(h.apply(r))
        self.assertEqual(h.call('Key','b'), ['Reject'])

    @unittest.skipUnless('--idle' in sys.argv,'long idle test')
    def test_idle(self):
        h = self.start()
        time.sleep(61)
        self.assertEqual(h.type('a','b','Space')[15], '明')

    def test_deadline_and_reset(self):
        h = self.start()
        h.type('a','b')
        r = h.call('Key','Space')
        time.sleep(.06)
        self.assertFalse(h.apply(r))
        self.assertEqual(h.document[1], '')
        h.focus()
        h.type(*'hello','Tab',',')
        self.assertEqual(h.document[2], 'hello ,')  # no surrounding text: no deletion
        for op in ['Cancel','Reset','Blur','Close']:
            r = h.call('Key','a')
            self.assertEqual(h.call(op)[0], 'Ok')
            self.assertFalse(h.apply(r))
            if op == 'Close':
                h.hello()
            h.focus()
            self.assertEqual(h.type('Space')[7],'pass')

    def test_alpha(self):
        h = self.start()
        h.type('Shift'); self.assertEqual(h.language,'EN')
        h.focus(); h.type(*'STM32');h.type(*'GPIO_PIN','Space')
        self.assertEqual(h.document[2],'STM32GPIO_PIN ')
        self.assertEqual(h.language,'EN')
        h.type('Shift'); self.assertEqual(h.language,'ZH')
        self.assertEqual(h.type('a','b','Left')[9],'1')
        self.assertEqual(h.type('Right')[9],'2')

    def test_prediction_ack(self):
        h = self.start()
        h.type(*'hello')
        frame = h.call('Key','Space')
        self.assertEqual(frame[15],'hello ')
        self.assertTrue(h.apply(frame,lost=True))
        ack = h.call('Applied',frame[14])
        self.assertEqual(ack[7:],['Prediction',frame[14],ack[9],'1','0','world'])
        self.assertEqual(h.call('Predict',frame[14],ack[9],'Shift',1),['Reject'])
        self.assertEqual(h.call('Predict',frame[14],1,'Tab',1),['Reject'])
        self.assertEqual(h.call('Applied',frame[14]),['Reject'])
        self.assertEqual(h.call('Predict',1,1),['Reject'])
        self.assertEqual(h.call('Predict',frame[14],2),['Reject'])
        self.assertTrue(h.apply(h.call('Predict',frame[14],ack[9],'Tab',1)))
        self.assertEqual(h.document[1],'hello world ')
        h.focus()
        self.assertEqual(h.call('Predict',frame[14],1),['Reject'])
        self.assertEqual(h.type('Tab')[7],'pass')

    def test_pages(self):
        h = self.start()
        first = h.type('a')
        page = h.type(*(['Down']*5))
        self.assertEqual(page[11:13], ['5','5'])
        self.assertEqual(h.call('Select',first[13],2), ['Reject'])
        r = h.call('Select',page[13],2)
        self.assertTrue(h.apply(r))
        self.assertEqual(h.document[1],page[19])

    def test_faults(self):
        h = self.launch()
        self.assertEqual(h.send('Hello',1,1,0,'base'), ['Reject'])
        self.assertEqual(h.send('Hello',1,2,0,'base'), ['Reject'])
        self.assertEqual(h.send('Hello',1,1,0,'other'), ['Reject'])
        h.hello()
        h.focus()
        h.type('a')
        h.proc.kill()
        self.assertIsNone(h.results.get(timeout=2))
        new = self.start()
        self.assertNotEqual(new.gen,h.gen)
        self.assertEqual(new.call('Key','b',owner=h.focused), ['Reject'])
        self.assertEqual(new.type('b')[8], 'b')
        self.assertNotEqual(self.launch('--public',HERE/'missing').proc.wait(2),0)
        for data in [b'\x01\0\x01\0', b'\x01\0\0\0\xff',b'\x03\0\0\0a']:
            bad = self.launch()
            bad.proc.stdin.write(data)
            bad.proc.stdin.close()
            self.assertNotEqual(bad.proc.wait(2),0)

    @unittest.skipUnless(PUBLIC,'public data')
    def test_public(self):
        root = HERE.parents[1]
        h = self.start('--public',root/'data')
        for line in (root/'research/rc1.tsv').read_text(encoding='utf8').splitlines():
            code, text, rank = line.split('\t')
            h.focus()
            r = h.type(*code)
            n = int(rank)-1
            if n >= 5:
                r = h.type(*(['Down']*(n//5*5)))
            self.assertEqual(r[17+n%5*2],text,code)
        h.focus()
        self.assertEqual(h.type(*'cangjie','Tab','Backspace')[8],'cangjie')
        h.type('Esc')
        self.assertEqual(h.type(*'phqm')[17],'性')
        h.focus()
        h.type('m','y','Down','Shift','Shift','Space')
        self.assertEqual(h.document[h.epoch],'my ')
        before = h.type('m','y')[17::2]
        self.assertEqual(h.type('Shift')[17::2],before[1::-1]+before[2:])

    @unittest.skipUnless(BENCH,'optional latency')
    def test_bench(self):
        t = time.perf_counter_ns
        start = t()
        h = self.launch()
        h.hello()
        ready = (t()-start)/1e6
        h.focus()
        samples = []
        for k in ['a','b','Space','Esc']*2500:
            start = t()
            r = h.call('Key',k)
            samples.append((t()-start)/1e6)
            self.assertTrue(h.apply(r))
        self.assertEqual(h.document[1], '明'*2500)
        print('ms ready first',ready,samples[0], 'p50/95/99/max',
              [sorted(samples)[i-1] for i in (5000,9500,9900,10000)],
              'over50',sum(x>50 for x in samples))


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('assertions required')
    unittest.main(argv=sys.argv[:1], verbosity=2)
