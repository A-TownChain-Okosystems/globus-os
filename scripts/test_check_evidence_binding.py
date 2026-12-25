"""Regression tests for fail-closed evidence binding checks."""
import unittest
from unittest.mock import patch

import check_evidence_binding


class CommitsTouchingCodeSinceTests(unittest.TestCase):
    def test_git_failure_is_unknown_not_zero(self):
        with patch.object(check_evidence_binding, "sh", return_value=None):
            self.assertIsNone(
                check_evidence_binding.commits_touching_code_since("abc1234", "def5678")
            )

    def test_malformed_git_count_is_unknown_not_zero(self):
        with patch.object(check_evidence_binding, "sh", return_value="not-a-count\n"):
            self.assertIsNone(
                check_evidence_binding.commits_touching_code_since("abc1234", "def5678")
            )

    def test_valid_zero_count_remains_zero(self):
        with patch.object(check_evidence_binding, "sh", return_value="0\n"):
            self.assertEqual(
                check_evidence_binding.commits_touching_code_since("abc1234", "def5678"),
                0,
            )

    def test_valid_positive_count_is_preserved(self):
        with patch.object(check_evidence_binding, "sh", return_value="3\n"):
            self.assertEqual(
                check_evidence_binding.commits_touching_code_since("abc1234", "def5678"),
                3,
            )


if __name__ == "__main__":
    unittest.main()
