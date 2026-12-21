#!/usr/bin/env python3
"""Fail-closed retrieval and validation of completed GitHub Actions evidence.

The workflow_run event invokes this after the source workflow has completed.
No empty, partial, mismatched, or non-successful response is treated as success.
Only the Python standard library is required.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone


API_ROOT = "https://api.github.com"
API_VERSION = "2022-11-28"
TRANSIENT_STATUS = {429, 500, 502, 503, 504}
MAX_PAGES = 100
MAX_RETRIES = 3


class EvidenceError(Exception):
    """Retrieval, schema, completeness, or semantic evidence failure."""


class PendingEvidence(EvidenceError):
    """The source run or one of its jobs has not completed."""


class GitHubAPI:
    def __init__(self, token, opener=None, sleeper=None, retries=MAX_RETRIES):
        if not token:
            raise EvidenceError("ERROR / UNKNOWN: GitHub token missing")
        self.token = token
        self.opener = opener or urllib.request.urlopen
        self.sleeper = sleeper or time.sleep
        self.retries = retries
        self.request_log = []

    def _request(self, url):
        parsed = urllib.parse.urlparse(url)
        if parsed.scheme != "https" or parsed.netloc != "api.github.com":
            raise EvidenceError("ERROR / UNKNOWN: API URL outside api.github.com")
        attempt = 0
        while True:
            req = urllib.request.Request(url, headers={
                "Accept": "application/vnd.github+json",
                "Authorization": "Bearer " + self.token,
                "X-GitHub-Api-Version": API_VERSION,
                "User-Agent": "ATC-governance-evidence-validator",
            })
            timestamp = datetime.now(timezone.utc).isoformat()
            try:
                response = self.opener(req, timeout=20)
                status = getattr(response, "status", 200)
                body = response.read()
                headers = response.headers
            except urllib.error.HTTPError as exc:
                status = exc.code
                body = exc.read()
                headers = exc.headers
                error_body = body.decode("utf-8", "replace")
                self.request_log.append({
                    "url": url, "http_status": status, "timestamp": timestamp,
                    "error_body": error_body[:4000],
                    "error_body_truncated": len(error_body) > 4000,
                })
                if status in TRANSIENT_STATUS or (
                    status == 403 and headers and
                    (headers.get("Retry-After") or headers.get("X-RateLimit-Remaining") == "0")
                ):
                    if attempt < self.retries:
                        retry_after = headers.get("Retry-After") if headers else None
                        try:
                            delay = int(retry_after) if retry_after is not None else 2 ** attempt
                        except (TypeError, ValueError):
                            delay = 2 ** attempt
                        self.sleeper(min(8, max(0, delay)))
                        attempt += 1
                        continue
                raise EvidenceError(f"ERROR / UNKNOWN: GitHub HTTP {status}: {body.decode('utf-8', 'replace')[:500]}")
            except (urllib.error.URLError, TimeoutError, OSError) as exc:
                self.request_log.append({
                    "url": url, "http_status": None, "timestamp": timestamp,
                    "transport_error": str(exc),
                })
                if attempt < self.retries:
                    self.sleeper(min(8, 2 ** attempt))
                    attempt += 1
                    continue
                raise EvidenceError(f"ERROR / UNKNOWN: transport retry exhaustion: {exc}") from exc

            self.request_log.append({
                "url": url, "http_status": status, "timestamp": timestamp,
            })
            if status in TRANSIENT_STATUS:
                if attempt < self.retries:
                    self.sleeper(min(8, 2 ** attempt))
                    attempt += 1
                    continue
                raise EvidenceError(f"ERROR / UNKNOWN: retry exhaustion after HTTP {status}")
            if status < 200 or status >= 300:
                raise EvidenceError(f"ERROR / UNKNOWN: GitHub HTTP {status}")
            if not body:
                raise EvidenceError("EMPTY / INCOMPLETE: empty HTTP response body")
            try:
                data = json.loads(body.decode("utf-8"))
            except (UnicodeDecodeError, json.JSONDecodeError) as exc:
                raise EvidenceError(f"ERROR / UNKNOWN: malformed JSON: {exc}") from exc
            return data, headers

    @staticmethod
    def _next_link(headers):
        link = headers.get("Link", "") if headers else ""
        for part in link.split(","):
            match = re.match(r'\s*<([^>]+)>;\s*rel="next"', part)
            if match:
                return match.group(1)
        return None

    def get_paginated(self, url, collection_key, allow_zero=False):
        origin = urllib.parse.urlparse(url)
        items = []
        page = 0
        expected_page = 1
        expected_total = None
        current = url
        seen = set()
        while current:
            page += 1
            if page > MAX_PAGES or current in seen:
                raise EvidenceError("INCOMPLETE: pagination limit or cycle detected")
            seen.add(current)
            parsed_current = urllib.parse.urlparse(current)
            if (parsed_current.scheme, parsed_current.netloc, parsed_current.path) != (
                origin.scheme, origin.netloc, origin.path
            ):
                raise EvidenceError("ERROR / UNKNOWN: pagination endpoint drift detected")
            original_query = urllib.parse.parse_qs(origin.query, keep_blank_values=True)
            current_query = urllib.parse.parse_qs(parsed_current.query, keep_blank_values=True)
            original_query.pop("page", None)
            current_page = current_query.pop("page", ["1"])
            if (
                current_query != original_query
                or len(current_page) != 1
                or not current_page[0].isdigit()
                or int(current_page[0]) != expected_page
            ):
                raise EvidenceError("ERROR / UNKNOWN: pagination filter/page sequence drift detected")
            data, headers = self._request(current)
            if not isinstance(data, dict):
                raise EvidenceError("ERROR / UNKNOWN: expected JSON object")
            if collection_key not in data or not isinstance(data[collection_key], list):
                raise EvidenceError(f"ERROR / UNKNOWN: missing or invalid {collection_key} collection")
            if "total_count" in data:
                total = data["total_count"]
                if not isinstance(total, int) or total < 0:
                    raise EvidenceError("ERROR / UNKNOWN: invalid total_count")
                if expected_total is not None and total != expected_total:
                    raise EvidenceError("INCOMPLETE: total_count changed during pagination")
                expected_total = total
            batch = data[collection_key]
            if not batch and (page > 1 or expected_total not in (0, None)):
                raise EvidenceError("EMPTY / INCOMPLETE: unexpected empty page")
            items.extend(batch)
            current = self._next_link(headers)
            expected_page += 1
        if not items and not allow_zero:
            raise EvidenceError("EMPTY / INCOMPLETE: required evidence collection is empty")
        if expected_total is not None and len(items) != expected_total:
            raise EvidenceError(
                f"INCOMPLETE: retrieved {len(items)} item(s), API reports {expected_total}"
            )
        return items, {"pages": page, "results": len(items), "expected_total": expected_total}


def validate_run_evidence(api, repo, run_id, expected_sha, expected_branch, expected_workflow_id=None):
    if not re.fullmatch(r"[0-9a-f]{40}", expected_sha or ""):
        raise EvidenceError("ERROR / UNKNOWN: expected SHA must be a full 40-character commit")
    if (
        not repo or len(repo.split("/")) != 2 or
        not str(run_id or "").isdigit() or
        not expected_branch or
        expected_workflow_id is None or not str(expected_workflow_id).isdigit()
    ):
        raise EvidenceError("ERROR / UNKNOWN: repository, numeric run/workflow ID, or expected branch missing")
    run_url = f"{API_ROOT}/repos/{repo}/actions/runs/{int(run_id)}"
    run, _ = api._request(run_url)
    if not isinstance(run, dict):
        raise EvidenceError("ERROR / UNKNOWN: workflow run response is not an object")
    required = ("id", "head_sha", "head_branch", "status", "conclusion", "workflow_id")
    missing = [key for key in required if key not in run]
    if missing:
        raise EvidenceError("ERROR / UNKNOWN: workflow run missing fields: " + ", ".join(missing))
    if run["id"] != int(run_id):
        raise EvidenceError("ERROR / UNKNOWN: workflow run ID mismatch")
    if run["head_sha"] != expected_sha:
        raise EvidenceError(
            f"ERROR / UNKNOWN: SHA mismatch expected={expected_sha} actual={run['head_sha']}"
        )
    if expected_branch and run["head_branch"] != expected_branch:
        raise EvidenceError(
            f"ERROR / UNKNOWN: branch mismatch expected={expected_branch} actual={run['head_branch']}"
        )
    if expected_workflow_id is not None and run["workflow_id"] != int(expected_workflow_id):
        raise EvidenceError("ERROR / UNKNOWN: workflow ID mismatch")
    if run["status"] != "completed":
        raise PendingEvidence(f"PENDING: workflow run status={run['status']}")
    if run["conclusion"] != "success":
        raise EvidenceError(f"ERROR / UNKNOWN: workflow conclusion={run['conclusion']}")

    jobs_url = f"{API_ROOT}/repos/{repo}/actions/runs/{int(run_id)}/jobs?per_page=100&page=1"
    jobs, pagination = api.get_paginated(jobs_url, "jobs", allow_zero=False)
    if pagination["expected_total"] is None:
        raise EvidenceError("ERROR / UNKNOWN: jobs response missing total_count")
    job_evidence = []
    for job in jobs:
        if (
            not isinstance(job, dict)
            or not all(k in job for k in ("id", "name", "status", "conclusion", "steps"))
            or not isinstance(job["id"], int)
            or not isinstance(job["name"], str) or not job["name"]
            or not isinstance(job["status"], str)
            or not isinstance(job["steps"], list)
        ):
            raise EvidenceError("ERROR / UNKNOWN: malformed job object")
        if job["status"] != "completed":
            raise PendingEvidence(f"PENDING: job {job.get('name')} status={job['status']}")
        if job["conclusion"] not in ("success", "skipped", "neutral"):
            raise EvidenceError(
                f"ERROR / UNKNOWN: job {job.get('name')} conclusion={job['conclusion']}"
            )
        steps = job["steps"]
        if not isinstance(steps, list) or not steps:
            raise EvidenceError(f"EMPTY / INCOMPLETE: job {job.get('name')} has no step evidence")
        step_evidence = []
        for step in steps:
            if (
                not isinstance(step, dict)
                or not all(k in step for k in ("name", "status", "conclusion", "number"))
                or not isinstance(step["number"], int)
                or not isinstance(step["name"], str) or not step["name"]
                or not isinstance(step["status"], str)
            ):
                raise EvidenceError(f"ERROR / UNKNOWN: malformed step in job {job.get('name')}")
            if step["status"] != "completed":
                raise PendingEvidence(
                    f"PENDING: step {job.get('name')}/{step.get('name')} status={step['status']}"
                )
            if step["conclusion"] not in ("success", "skipped", "neutral"):
                raise EvidenceError(
                    f"ERROR / UNKNOWN: step {job.get('name')}/{step.get('name')} "
                    f"conclusion={step['conclusion']}"
                )
            step_evidence.append({
                "number": step["number"], "name": step["name"],
                "status": step["status"], "conclusion": step["conclusion"],
            })
        job_evidence.append({
            "id": job["id"], "name": job["name"], "status": job["status"],
            "conclusion": job["conclusion"], "html_url": job.get("html_url"),
            "steps": step_evidence,
        })
    return {
        "outcome": "SUCCESS",
        "repository": repo,
        "run_id": int(run_id),
        "run_attempt": run.get("run_attempt"),
        "workflow_id": run["workflow_id"],
        "expected_sha": expected_sha,
        "actual_sha": run["head_sha"],
        "expected_branch": expected_branch,
        "actual_branch": run["head_branch"],
        "run_status": run["status"],
        "run_conclusion": run["conclusion"],
        "jobs": job_evidence,
        "pagination": pagination,
        "requests": api.request_log,
        "validated_at": datetime.now(timezone.utc).isoformat(),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY"))
    parser.add_argument("--run-id", default=os.environ.get("SOURCE_RUN_ID"))
    parser.add_argument("--sha", default=os.environ.get("EXPECTED_HEAD_SHA"))
    parser.add_argument("--branch", default=os.environ.get("EXPECTED_HEAD_BRANCH"))
    parser.add_argument("--workflow-id", default=os.environ.get("EXPECTED_WORKFLOW_ID"))
    parser.add_argument("--output", default=os.environ.get("EVIDENCE_OUTPUT", "github-api-evidence.json"))
    args = parser.parse_args()
    try:
        api = GitHubAPI(os.environ.get("GITHUB_TOKEN"))
        evidence = validate_run_evidence(
            api, args.repo, args.run_id, args.sha, args.branch, args.workflow_id
        )
        with open(args.output, "w", encoding="utf-8") as handle:
            json.dump(evidence, handle, indent=2, sort_keys=True)
            handle.write("\n")
        print(
            f"SUCCESS: run={evidence['run_id']} sha={evidence['actual_sha']} "
            f"jobs={len(evidence['jobs'])} pages={evidence['pagination']['pages']}"
        )
        return 0
    except PendingEvidence as exc:
        print(json.dumps({
            "outcome": "PENDING", "error": str(exc),
            "requests": api.request_log if "api" in locals() else [],
        }, indent=2), file=sys.stderr)
        return 3
    except EvidenceError as exc:
        print(json.dumps({
            "outcome": "EMPTY / INCOMPLETE" if str(exc).startswith(("EMPTY", "INCOMPLETE")) else "ERROR / UNKNOWN",
            "error": str(exc),
            "requests": api.request_log if "api" in locals() else [],
        }, indent=2), file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
