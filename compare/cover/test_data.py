"""Check the synthetic benchmark input without downloading maps or loading GEOS."""
import hashlib
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import data


class MapTests(unittest.TestCase):
    def test_map_names(self):
        script = [sys.executable, data.__file__]
        self.assertIn("parcels N", subprocess.check_output(script, text=True))
        unknown = subprocess.run([*script, "unknown"], capture_output=True, text=True)
        self.assertNotEqual(unknown.returncode, 0)
        self.assertIn("no map is called unknown", unknown.stderr)

    def test_parcels(self):
        name = "parcels-2000"
        areas, gap = data.load("parcels", "2000")[name]
        self.assertEqual((len(areas), gap), (2000, 100))
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / f"{name}.txt"
            data.write_map(path, areas, [name])
            self.assertEqual(
                hashlib.sha256(path.read_bytes()).hexdigest(),
                "29c74287eeb05b9dc3cd84ef7d6185d16a9550561123103ea112b60e819ee0a2",
            )


if __name__ == "__main__":
    unittest.main()
