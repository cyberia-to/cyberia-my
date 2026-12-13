#!/usr/bin/env python3
"""tests of the divisions build's HDX reader: python3 scripts/build-divisions_test.py"""
import importlib.util, json, os, tempfile, unittest, zipfile
from pathlib import Path

spec = importlib.util.spec_from_file_location("build_divisions", Path(__file__).resolve().parent / "build-divisions.py")
bd = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bd)

PACKAGE = {"success": True, "result": {"resources": [
    {"format": "XLSX", "url": "https://example.invalid/idn.xlsx"},
    {"format": "GeoJSON", "url": "https://example.invalid/idn_admin_boundaries.geojson.zip"}]}}
FEATURE = {"type": "Feature", "properties": {"adm3_pcode": "IDN.001.001.001", "adm3_name": "Teupah Selatan"},
           "geometry": {"type": "Polygon", "coordinates": [[[96.0, 2.0], [96.1, 2.0], [96.1, 2.1], [96.0, 2.0]]]}}


def cache(tmp, package=PACKAGE, members=None):
    """A cache dir get() finds already full: the package answer and the GeoJSON archive."""
    with open(os.path.join(tmp, "hdx-IDN.json"), "w", encoding="utf-8") as f:
        json.dump(package, f)
    members = {"idn_admin3.geojson": {"type": "FeatureCollection", "features": [FEATURE]}} if members is None else members
    with zipfile.ZipFile(os.path.join(tmp, "hdx-IDN.geojson.zip"), "w") as z:
        for name, gj in members.items():
            z.writestr(name, json.dumps(gj))
    return tmp


class HdxLevel(unittest.TestCase):
    def test_reads_the_name_of_the_level(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = bd.hdx_level(cache(tmp), "IDN", 3)
            self.assertEqual(path, os.path.join(tmp, "IDN-ADM3-h.geojson"))
            with open(path, encoding="utf-8") as f:
                feats = json.load(f)["features"]
            self.assertEqual([f["properties"]["shapeName"] for f in feats], ["Teupah Selatan"])
            self.assertEqual(feats[0]["geometry"], FEATURE["geometry"])

    def test_an_unnamed_level_is_dropped_not_written(self):
        """The property key is not what the archive calls the name: no file, no silent 'IDN' for every desa."""
        wrong = {"idn_admin3.geojson": {"type": "FeatureCollection", "features": [
            {"type": "Feature", "properties": {"name": "Teupah Selatan"}, "geometry": FEATURE["geometry"]}]}}
        with tempfile.TemporaryDirectory() as tmp:
            self.assertIsNone(bd.hdx_level(cache(tmp, members=wrong), "IDN", 3))
            self.assertFalse(os.path.exists(os.path.join(tmp, "IDN-ADM3-h.geojson")))

    def test_a_missing_member_is_dropped(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertIsNone(bd.hdx_level(cache(tmp), "IDN", 4))

    def test_an_error_answer_is_one_missing_extra(self):
        """package_show answering an error is a level lost, not a KeyError hours into the build."""
        with tempfile.TemporaryDirectory() as tmp:
            self.assertIsNone(bd.hdx_level(cache(tmp, package={"success": False, "error": {"message": "Not found"}}), "IDN", 3))

    def test_a_level_already_in_the_cache_is_kept(self):
        with tempfile.TemporaryDirectory() as tmp:
            done = os.path.join(tmp, "IDN-ADM3-h.geojson")
            with open(done, "w", encoding="utf-8") as f:
                json.dump({"type": "FeatureCollection", "features": []}, f)
            self.assertEqual(bd.hdx_level(tmp, "IDN", 3), done)


if __name__ == "__main__":
    unittest.main(verbosity=2)
