"""Tests for fail-closed GitHub API retrieval and Run -> Job -> Step evidence."""
import io
import json
import unittest
from email.message import Message
from unittest.mock import Mock

from github_api_evidence import (
    EvidenceError, GitHubAPI, PendingEvidence, validate_run_evidence,
)


class FakeResponse:
    def __init__(self, payload, headers=None, status=200):
        self.body = payload if isinstance(payload, bytes) else json.dumps(payload).encode()
        self.headers = Message()
        for key, value in (headers or {}).items():
            self.headers[key] = value
        self.status = status

    def read(self):
        return self.body


def good_run():
    return {
        "id": 77, "head_sha": "a" * 40, "head_branch": "feature/test",
        "status": "completed", "conclusion": "success", "workflow_id": 9,
        "run_attempt": 2,
    }


def good_jobs():
    return {"total_count": 1, "jobs": [{
        "id": 88, "name": "audit", "status": "completed",
        "conclusion": "success", "html_url": "https://github.com/example/repo/actions/runs/77/job/88",
        "steps": [{"number": 1, "name": "checkout", "status": "completed", "conclusion": "success"}],
    }]}


class GitHubAPIEvidenceTests(unittest.TestCase):
    def api(self, responses):
        queue = list(responses)
        opener = Mock(side_effect=lambda request, timeout=20: queue.pop(0))
        return GitHubAPI("test-token", opener=opener, sleeper=Mock()), opener

    def validate(self, api):
        return validate_run_evidence(api, "example/repo", 77, "a" * 40, "feature/test", 9)

    def test_valid_run_job_step_chain(self):
        api, _ = self.api([FakeResponse(good_run()), FakeResponse(good_jobs())])
        result = self.validate(api)
        self.assertEqual(result["outcome"], "SUCCESS")
        self.assertEqual(result["jobs"][0]["steps"][0]["name"], "checkout")
        self.assertEqual(result["pagination"]["results"], 1)

    def test_empty_jobs_is_incomplete_not_success(self):
        api, _ = self.api([FakeResponse(good_run()), FakeResponse({"total_count": 0, "jobs": []})])
        with self.assertRaisesRegex(EvidenceError, "empty"):
            self.validate(api)

    def test_contract_permitted_zero_results_are_distinct(self):
        api, _ = self.api([FakeResponse({"total_count": 0, "items": []})])
        items, meta = api.get_paginated(
            "https://api.github.com/repos/example/repo/labels?per_page=100&page=1",
            "items", allow_zero=True,
        )
        self.assertEqual(items, [])
        self.assertEqual(meta["expected_total"], 0)

    def test_required_count_cannot_be_omitted(self):
        api, _ = self.api([FakeResponse(good_run()), FakeResponse({"jobs": good_jobs()["jobs"]})])
        with self.assertRaisesRegex(EvidenceError, "missing total_count"):
            self.validate(api)

    def test_empty_object_and_wrong_json_type_fail_closed(self):
        for payload in ({}, [], {"jobs": "not-a-list"}):
            api, _ = self.api([FakeResponse(good_run()), FakeResponse(payload)])
            with self.assertRaises(EvidenceError):
                self.validate(api)

    def test_missing_required_run_fields_fail(self):
        run = good_run()
        del run["head_sha"]
        api, _ = self.api([FakeResponse(run)])
        with self.assertRaisesRegex(EvidenceError, "missing fields"):
            self.validate(api)

    def test_wrong_sha_or_branch_fails(self):
        run = good_run()
        run["head_sha"] = "b" * 40
        api, _ = self.api([FakeResponse(run)])
        with self.assertRaisesRegex(EvidenceError, "SHA mismatch"):
            self.validate(api)
        run = good_run()
        run["head_branch"] = "main"
        api, _ = self.api([FakeResponse(run)])
        with self.assertRaisesRegex(EvidenceError, "branch mismatch"):
            self.validate(api)

    def test_queued_run_is_pending(self):
        run = good_run()
        run["status"] = "in_progress"
        api, _ = self.api([FakeResponse(run)])
        with self.assertRaises(PendingEvidence):
            self.validate(api)

    def test_failed_job_and_step_are_errors(self):
        jobs = good_jobs()
        jobs["jobs"][0]["conclusion"] = "failure"
        api, _ = self.api([FakeResponse(good_run()), FakeResponse(jobs)])
        with self.assertRaisesRegex(EvidenceError, "conclusion=failure"):
            self.validate(api)
        jobs = good_jobs()
        jobs["jobs"][0]["steps"][0]["conclusion"] = "failure"
        api, _ = self.api([FakeResponse(good_run()), FakeResponse(jobs)])
        with self.assertRaisesRegex(EvidenceError, "conclusion failure"):
            self.validate(api)

    def test_pagination_collects_all_pages_and_checks_total(self):
        first = FakeResponse(
            {"total_count": 2, "jobs": [good_jobs()["jobs"][0]]},
            {"Link": '<https://api.github.com/repos/example/repo/actions/runs/77/jobs?per_page=100&page=2>; rel="next"'},
        )
        second_job = dict(good_jobs()["jobs"][0], id=89, name="second")
        second = FakeResponse({"total_count": 2, "jobs": [second_job]})
        api, _ = self.api([FakeResponse(good_run()), first, second])
        result = self.validate(api)
        self.assertEqual(len(result["jobs"]), 2)
        self.assertEqual(result["pagination"]["pages"], 2)

    def test_missing_page_detected_by_total_count(self):
        api, _ = self.api([FakeResponse(good_run()), FakeResponse({"total_count": 2, "jobs": [good_jobs()["jobs"][0]]})])
        with self.assertRaisesRegex(EvidenceError, "retrieved 1"):
            self.validate(api)

    def test_empty_http_body_is_incomplete(self):
        api, _ = self.api([FakeResponse(b"")])
        with self.assertRaisesRegex(EvidenceError, "empty HTTP response body"):
            api._request("https://api.github.com/test")

    def test_pagination_endpoint_drift_fails(self):
        first = FakeResponse(
            {"total_count": 2, "jobs": [good_jobs()["jobs"][0]]},
            {"Link": '<https://api.github.com/repos/other/repo/actions/runs/77/jobs?page=2>; rel="next"'},
        )
        api, _ = self.api([first])
        with self.assertRaisesRegex(EvidenceError, "endpoint drift"):
            api.get_paginated(
                "https://api.github.com/repos/example/repo/actions/runs/77/jobs?per_page=100&page=1",
                "jobs",
            )

    def test_pagination_query_filter_drift_fails(self):
        first = FakeResponse(
            {"total_count": 2, "jobs": [good_jobs()["jobs"][0]]},
            {"Link": '<https://api.github.com/repos/example/repo/actions/runs/77/jobs?per_page=50&page=2>; rel="next"'},
        )
        api, _ = self.api([first])
        with self.assertRaisesRegex(EvidenceError, "query drift"):
            api.get_paginated(
                "https://api.github.com/repos/example/repo/actions/runs/77/jobs?per_page=100&page=1",
                "jobs",
            )

    def test_malformed_json_fails(self):
        api, _ = self.api([FakeResponse(b"{not-json")])
        with self.assertRaisesRegex(EvidenceError, "malformed JSON"):
            self.validate(api)

    def test_transient_http_error_retries_then_recovers(self):
        from urllib.error import HTTPError
        failure = HTTPError("https://api.github.com/test", 503, "busy", Message(), io.BytesIO(b"retry"))
        opener = Mock(side_effect=[failure, FakeResponse(good_run()), FakeResponse(good_jobs())])
        sleeper = Mock()
        api = GitHubAPI("token", opener=opener, sleeper=sleeper)
        result = self.validate(api)
        self.assertEqual(result["outcome"], "SUCCESS")
        sleeper.assert_called_once()

    def test_auth_and_not_found_are_not_retried(self):
        from urllib.error import HTTPError
        for status in (401, 403, 404):
            failure = HTTPError("https://api.github.com/test", status, "denied", Message(), io.BytesIO(b"denied"))
            opener = Mock(side_effect=[failure])
            sleeper = Mock()
            api = GitHubAPI("token", opener=opener, sleeper=sleeper)
            with self.assertRaises(EvidenceError):
                api._request("https://api.github.com/test")
            self.assertEqual(opener.call_count, 1)
            sleeper.assert_not_called()

    def test_transport_retry_exhaustion_fails(self):
        from urllib.error import URLError
        opener = Mock(side_effect=URLError("offline"))
        api = GitHubAPI("token", opener=opener, sleeper=Mock(), retries=2)
        with self.assertRaisesRegex(EvidenceError, "transport retry exhaustion"):
            api._request("https://api.github.com/test")
        self.assertEqual(opener.call_count, 3)


if __name__ == "__main__":
    unittest.main()
