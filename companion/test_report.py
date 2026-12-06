import struct
import unittest
from report import decode_report

def packet(*records):
    return b"BBRP" + struct.pack("<HB", 1, len(records)) + b"".join(struct.pack("<BBBBHIH", *r) for r in records)

class ReportTests(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(decode_report(packet((23,2,4,1,1,100,0)))[0]["status"], "PASS")
    def test_invalid(self):
        record = (23,2,4,1,1,100,0)
        for data in (packet(record)[:-1], packet(record,record), packet((44,0,0,0,1,0,0)), packet((23,2,1,1,1,100,0)), b""):
            with self.subTest(data=data), self.assertRaises(ValueError):
                decode_report(data)

if __name__ == "__main__":
    unittest.main()
