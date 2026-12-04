import io
import json
import tempfile
import unittest
import zipfile
from pathlib import Path
from xml.etree import ElementTree as ET

from migrate import convert


class MigrationTest(unittest.TestCase):
    def test_importers(self):
        url = "http://127.0.0.1:9000"
        route = {"name": "orders", "base_path": "/orders", "upstream": url}
        kong = {"_format_version": "3.0", "services": [{"name": "orders", "url": url, "routes": [{"paths": ["/orders"]}]}]}
        flex = {"apiVersion": "gateway.mulesoft.com/v1alpha1", "kind": "ApiInstance", "metadata": {"name": "orders"},
                "spec": {"address": "http://0.0.0.0:8080/orders", "services": {"backend": {"address": url}}}}
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "input"
            for kind, doc in [("kong", kong), ("mulesoft", flex), ("generic", route)]:
                with self.subTest(kind=kind):
                    source.write_text(json.dumps(doc))
                    bundle = convert(kind, source)
                    with zipfile.ZipFile(io.BytesIO(bundle)) as archive:
                        get = lambda name: ET.fromstring(archive.read("apiproxy/" + name))
                        self.assertEqual(get("orders.xml").get("name"), "orders")
                        self.assertEqual(get("proxies/default.xml").findtext(".//BasePath"), "/orders")
                        self.assertEqual(get("targets/default.xml").findtext(".//URL"), url)
                    source.write_bytes(bundle)
                    self.assertEqual(convert("apigee", source), bundle)
                    doc["plugins"] = [{"name": "key-auth"}]
                    source.write_text(json.dumps(doc))
                    with self.assertRaises(ValueError):
                        convert(kind, source)


if __name__ == "__main__":
    unittest.main()
