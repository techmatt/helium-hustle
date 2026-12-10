"""Tests for gaps.py: `python scripts/art/test_gaps.py` (about a second, no build)."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gaps  # noqa: E402


def content(**over):
    base = {"buildings": [], "projects": [], "research": [], "events": [], "scenes": []}
    base.update(over)
    return base


def files(**over):
    base = {k: set() for k in gaps.KINDS}
    base.update(over)
    return base


class Gaps(unittest.TestCase):
    def test_own_id_kinds(self):
        c = content(
            buildings=[{"id": "smelter"}, {"id": "forge"}],
            projects=[{"id": "ship_ark", "group": "ships"}],
            research=[{"id": "programming"}],
        )
        found = gaps.gaps(c, files(buildings={"smelter"}, research={"programming"}))
        self.assertEqual(found["buildings"], ["forge: no art (buildings/forge.webp)"])
        self.assertEqual(len(found["projects"]), 1)
        self.assertIn("Ships card", found["projects"][0])
        self.assertEqual(found["research"], [])
        # P2 (311): a warship's project lends its ship's space art.
        found = gaps.gaps(c, {**files(), "space": {"ark"}})
        self.assertEqual(found["projects"], [])

    def test_quests(self):
        c = content(
            events=[
                {"id": "q1", "category": "story", "picture": "dawn"},
                {"id": "q2", "category": "side", "picture": "dawn"},
                {"id": "q3", "category": "story", "picture": "dusk"},
                {"id": "q4", "category": "story"},
                {"id": "e1", "category": "ongoing"},
            ]
        )
        found = gaps.gaps(c, files(quests={"dawn"}))
        self.assertEqual(
            found["quests"],
            [
                "q2: borrows q1's art (dawn.webp)",
                "q3: no art (quests/dusk.webp missing)",
                "q4: no art (no stem)",
            ],
        )

    def test_slides_owner_is_the_slide_named_for_the_stem(self):
        c = content(
            scenes=[
                {"id": "a", "slides": [{"id": "x", "image": "y"}, {"id": "z", "image": "z"}]},
                {"id": "b", "slides": [{"id": "y", "image": "y"}, {"id": "w", "image": "z"}, {"id": "v", "image": "v"}]},
            ]
        )
        found = gaps.gaps(c, files(slides={"y", "z"}))
        self.assertEqual(
            found["slides"],
            [
                "x (scene a): borrows y's art (y.webp)",
                "w (scene b): borrows z's art (z.webp)",
                "v (scene b): no art (scenes/v.webp missing)",
            ],
        )

    def test_runs_on_this_checkout(self):
        c, f = gaps.load(gaps.ROOT)
        found = gaps.gaps(c, f)
        self.assertEqual(set(found), set(gaps.KINDS))


if __name__ == "__main__":
    unittest.main()
