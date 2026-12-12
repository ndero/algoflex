from pathlib import Path

import pytest

from algoflex import db
from algoflex.types import Attempt, Draft


@pytest.fixture
def test_db(tmp_path: Path):
    db_path = tmp_path / "algoflex_test.db"

    db._CONNECTION = None

    connection = db.get_db(db_path)

    yield connection

    connection.close()
    db._CONNECTION = None


# Schema and initialization
class TestSchema:
    def test_database_initializes(self, test_db):
        tables = {
            row["name"]
            for row in test_db.execute(
                """
                SELECT name
                FROM sqlite_master
                WHERE type = 'table'
                """
            )
        }

        assert tables >= {"languages", "attempts", "drafts", "settings"}

    def test_languages_are_initialized(self, test_db):
        rows = test_db.execute(
            "SELECT lang_id, lang FROM languages ORDER BY lang_id"
        ).fetchall()

        assert len(rows) == len(db.Language)
        assert {row["lang"] for row in rows} == {
            language.slug for language in db.Language
        }

    def test_foreign_keys_are_enabled(self, test_db):
        enabled = test_db.execute("PRAGMA foreign_keys").fetchone()[0]

        assert enabled == 1


# Attempts
class TestAttempts:
    @staticmethod
    def add(
        *,
        problem_id: int = 1,
        status: db.RunStatus = db.RunStatus.PASSED,
        elapsed: float = 1.0,
        created_at: float = 1.0,
        code: str = "code",
        lang_id: db.Language = db.Language.PYTHON,
    ) -> Attempt:
        attempt: Attempt = {
            "problem_id": problem_id,
            "status": status,
            "elapsed": elapsed,
            "created_at": created_at,
            "code": code,
            "lang_id": lang_id,
        }
        db.add_attempt(attempt)
        return attempt

    def test_add_attempt(self, test_db):
        self.add(
            problem_id=42,
            status=db.RunStatus.PASSED,
            elapsed=1.25,
            created_at=1000.0,
            code="print('hello')",
            lang_id=db.Language.PYTHON,
        )

        row = test_db.execute("SELECT * FROM attempts").fetchone()

        assert row["problem_id"] == 42
        assert row["status"] == db.RunStatus.PASSED
        assert row["elapsed"] == 1.25
        assert row["created_at"] == 1000.0
        assert row["code"] == "print('hello')"
        assert row["lang_id"] == db.Language.PYTHON

    def test_attempts_preserve_language(self, test_db):
        self.add(
            problem_id=1,
            elapsed=1.0,
            created_at=1.0,
            code="print('python')",
            lang_id=db.Language.PYTHON,
        )
        self.add(
            problem_id=1,
            elapsed=2.0,
            created_at=2.0,
            code="fn main() {}",
            lang_id=db.Language.RUST,
        )

        rows = db.get_recent_attempts(2)

        assert [row["lang_id"] for row in rows] == [
            db.Language.RUST,
            db.Language.PYTHON,
        ]

    def test_problem_pass_ratio_counts_passed_and_total(self, test_db):
        self.add(
            problem_id=1,
            status=db.RunStatus.PASSED,
            elapsed=1.0,
            created_at=1.0,
            code="pass",
        )
        self.add(
            problem_id=1,
            status=db.RunStatus.FAILED,
            elapsed=2.0,
            created_at=2.0,
            code="fail",
        )
        self.add(
            problem_id=1,
            status=db.RunStatus.PASSED,
            elapsed=3.0,
            created_at=3.0,
            code="pass",
        )

        assert db.get_problem_pass_ratio(1) == (2, 3)

    def test_problem_pass_ratio_for_unknown_problem(self, test_db):
        assert db.get_problem_pass_ratio(999) == (0, 0)

    def test_recent_attempts_orders_by_created_at_desc(self, test_db):
        for created_at in (10.0, 30.0, 20.0):
            self.add(created_at=created_at, elapsed=created_at, code=str(created_at))

        rows = db.get_recent_attempts(2)

        assert [row["created_at"] for row in rows] == [30.0, 20.0]

    def test_recent_attempts_filters_by_problem(self, test_db):
        for problem_id, created_at in ((1, 10.0), (2, 20.0), (1, 30.0)):
            self.add(problem_id=problem_id, created_at=created_at)

        rows = db.get_recent_attempts(n=-1, problem_id=1)

        assert [row["created_at"] for row in rows] == [30.0, 10.0]

    def test_recent_attempts_breaks_timestamp_tie_with_attempt_id(self, test_db):
        for code in ("first", "second"):
            self.add(created_at=100.0, code=code)

        rows = db.get_recent_attempts(2)

        assert [row["code"] for row in rows] == ["second", "first"]

    def test_best_attempts_only_uses_passed_attempts(self, test_db):
        self.add(status=db.RunStatus.FAILED, elapsed=0.1, created_at=1.0, code="failed")
        self.add(status=db.RunStatus.PASSED, elapsed=2.0, created_at=2.0, code="passed")

        rows = db.get_best_attempts(problem_id=1)

        assert len(rows) == 1
        assert rows[0]["code"] == "passed"

    def test_best_attempts_returns_fastest_attempt(self, test_db):
        for elapsed in (5.0, 2.0, 3.0):
            self.add(elapsed=elapsed, created_at=elapsed, code=str(elapsed))

        rows = db.get_best_attempts(n=-1, problem_id=1)

        assert [row["elapsed"] for row in rows] == [2.0, 3.0, 5.0]

    def test_best_attempts_returns_best_per_problem(self, test_db):
        for problem_id, elapsed in [(1, 5.0), (1, 2.0), (2, 8.0), (2, 3.0), (3, 1.0)]:
            self.add(
                problem_id=problem_id,
                elapsed=elapsed,
                created_at=elapsed,
                code=str(elapsed),
            )

        rows = db.get_best_attempts(n=-1)

        assert [(row["problem_id"], row["elapsed"]) for row in rows] == [
            (3, 1.0),
            (1, 2.0),
            (2, 3.0),
        ]

    def test_attempts_today_counts_today_only(self, test_db, monkeypatch):
        monkeypatch.setattr(db, "day_start", lambda: 100.0)

        for problem_id, status, created_at in [
            (1, db.RunStatus.PASSED, 99.0),  # yesterday
            (1, db.RunStatus.PASSED, 100.0),  # today
            (2, db.RunStatus.FAILED, 110.0),  # today
            (3, db.RunStatus.PASSED, 120.0),  # today
        ]:
            self.add(problem_id=problem_id, status=status, created_at=created_at)

        assert db.get_attempts_for_period() == (2, 3)

    def test_attempts_this_month_counts_this_month_only(self, test_db, monkeypatch):
        monkeypatch.setattr(db, "month_start", lambda: 100.0)

        for problem_id, status, created_at in [
            (1, db.RunStatus.PASSED, 99.0),  # last month
            (1, db.RunStatus.PASSED, 100.0),  # this month
            (2, db.RunStatus.FAILED, 110.0),  # this month
            (3, db.RunStatus.PASSED, 120.0),  # this month
        ]:
            self.add(problem_id=problem_id, status=status, created_at=created_at)

        assert db.get_attempts_for_period("month") == (2, 3)

    def test_attempts_this_year_counts_this_year_only(self, test_db, monkeypatch):
        monkeypatch.setattr(db, "year_start", lambda: 100.0)

        for problem_id, status, created_at in [
            (1, db.RunStatus.PASSED, 99.0),  # last year
            (1, db.RunStatus.PASSED, 100.0),  # this year
            (2, db.RunStatus.FAILED, 110.0),  # this year
            (3, db.RunStatus.PASSED, 120.0),  # this year
        ]:
            self.add(problem_id=problem_id, status=status, created_at=created_at)

        assert db.get_attempts_for_period("year") == (2, 3)

    def test_passed_problem_ids(self, test_db):
        for problem_id, status in (
            (1, db.RunStatus.PASSED),
            (1, db.RunStatus.FAILED),
            (2, db.RunStatus.PASSED),
            (3, db.RunStatus.FAILED),
        ):
            self.add(problem_id=problem_id, status=status)

        assert db.get_passed_problem_ids() == {1, 2}

    def test_passed_problem_ids_empty(self, test_db):
        assert db.get_passed_problem_ids() == set()

    def test_most_attempted_problems(self, test_db):
        for problem_id, status in [
            (1, db.RunStatus.PASSED),
            (1, db.RunStatus.FAILED),
            (1, db.RunStatus.PASSED),
            (2, db.RunStatus.PASSED),
            (2, db.RunStatus.FAILED),
            (3, db.RunStatus.PASSED),
        ]:
            self.add(problem_id=problem_id, status=status)

        rows = db.get_most_attempted_problems(3)

        assert [
            (row["problem_id"], row["total_count"], row["passed_count"]) for row in rows
        ] == [
            (1, 3, 2),
            (2, 2, 1),
            (3, 1, 1),
        ]


# Drafts
class TestDrafts:
    @staticmethod
    def save(
        *,
        problem_id: int = 10,
        lang_id: db.Language = db.Language.PYTHON,
        code: str = "print('hello')",
        elapsed: float = 1.0,
        updated_at: float = 100.0,
    ) -> Draft:
        draft: Draft = {
            "problem_id": problem_id,
            "lang_id": lang_id,
            "code": code,
            "elapsed": elapsed,
            "updated_at": updated_at,
        }
        db.add_draft(draft)
        return draft

    def test_add_and_get_draft(self, test_db):
        self.save(
            problem_id=10,
            lang_id=db.Language.PYTHON,
            code="print('hello')",
            elapsed=5.5,
            updated_at=100.0,
        )

        row = db.get_draft(10, db.Language.PYTHON)

        assert row is not None
        assert row["problem_id"] == 10
        assert row["lang_id"] == db.Language.PYTHON
        assert row["code"] == "print('hello')"
        assert row["elapsed"] == 5.5
        assert row["updated_at"] == 100.0

    def test_get_missing_draft_returns_none(self, test_db):
        assert db.get_draft(999, db.Language.PYTHON) is None

    def test_add_draft_updates_existing_draft(self, test_db):
        self.save(code="first", elapsed=1.0, updated_at=100.0)
        self.save(code="second", elapsed=2.0, updated_at=200.0)

        row = db.get_draft(10, db.Language.PYTHON)

        assert row["code"] == "second"
        assert row["elapsed"] == 2.0
        assert row["updated_at"] == 200.0

    def test_drafts_are_separate_per_language(self, test_db):
        self.save(lang_id=db.Language.PYTHON, code="python code")
        self.save(lang_id=db.Language.RUST, code="rust code")

        assert db.get_draft(10, db.Language.PYTHON)["code"] == "python code"
        assert db.get_draft(10, db.Language.RUST)["code"] == "rust code"

    def test_delete_draft(self, test_db):
        self.save()

        db.delete_draft(10, db.Language.PYTHON)

        assert db.get_draft(10, db.Language.PYTHON) is None

    def test_delete_missing_draft_is_noop(self, test_db):
        db.delete_draft(999, db.Language.PYTHON)


class TestShuffleSeed:
    def test_get_seed_returns_none_when_never_set(self, test_db):
        assert db.get_shuffle_seed() is None

    def test_new_seed_persists_value(self, test_db):
        seed = db.new_shuffle_seed()

        assert db.get_shuffle_seed() == seed

    def test_new_seed_returns_non_negative_int(self, test_db):
        seed = db.new_shuffle_seed()

        assert isinstance(seed, int)
        assert 0 <= seed < 2**64

    def test_new_seed_overwrites_previous(self, test_db):
        db.new_shuffle_seed()
        second = db.new_shuffle_seed()

        rows = (
            db.get_db()
            .execute("SELECT value FROM settings WHERE key = 'shuffle_seed'")
            .fetchall()
        )

        # exactly one row (the upsert replaced, it didn't insert a second)
        assert len(rows) == 1
        assert int(rows[0]["value"]) == second

    def test_get_seed_reads_directly_inserted_value(self, test_db):
        conn = db.get_db()
        conn.execute(
            "INSERT INTO settings(key, value) VALUES('shuffle_seed', ?)",
            ("12345",),
        )
        conn.commit()

        assert db.get_shuffle_seed() == 12345

    def test_get_seed_ignores_other_settings_keys(self, test_db):
        conn = db.get_db()
        conn.execute(
            "INSERT INTO settings(key, value) VALUES(?, ?)",
            ("theme", "dark"),
        )
        conn.commit()

        assert db.get_shuffle_seed() is None


class TestOrderProblems:
    def test_none_seed_preserves_input_order(self):
        assert db.order_problems([3, 1, 2], None) == [3, 1, 2]

    def test_none_seed_returns_new_list(self):
        original = [3, 1, 2]

        result = db.order_problems(original, None)

        assert result == original
        assert result is not original

    def test_same_seed_gives_same_order(self):
        ids = list(range(50))

        assert db.order_problems(ids, seed=42) == db.order_problems(ids, seed=42)

    def test_different_seeds_give_different_order(self):
        ids = list(range(50))

        assert db.order_problems(ids, seed=1) != db.order_problems(ids, seed=2)

    def test_result_is_permutation_of_input(self):
        ids = list(range(50))

        assert sorted(db.order_problems(ids, seed=42)) == sorted(ids)

    def test_does_not_mutate_input(self):
        ids = [3, 1, 2]

        db.order_problems(ids, seed=42)

        assert ids == [3, 1, 2]

    def test_order_independent_of_input_order(self):
        a = db.order_problems([3, 1, 2], seed=42)
        b = db.order_problems([1, 2, 3], seed=42)
        c = db.order_problems([2, 3, 1], seed=42)

        assert a == b == c

    def test_seed_zero_is_distinct_from_none(self):
        ids = list(range(20))

        # 0 must be treated as a real seed, not as "no shuffle"
        assert db.order_problems(ids, seed=0) != db.order_problems(ids, None)

    def test_empty_input(self):
        assert db.order_problems([], seed=42) == []

    def test_single_problem(self):
        assert db.order_problems([7], seed=42) == [7]

    def test_relative_order_stable_when_problems_removed(self):
        full = [1, 2, 3, 4, 5]
        subset = [1, 3, 5]

        full_order = db.order_problems(full, seed=42)
        subset_order = db.order_problems(subset, seed=42)

        # removing problems must not reshuffle the survivors relative to each other
        assert subset_order == [pid for pid in full_order if pid in subset]


class TestShuffleRoundTrip:
    def test_persisted_seed_drives_the_same_order(self, test_db):
        ids = list(range(50))

        seed = db.new_shuffle_seed()
        persisted = db.get_shuffle_seed()

        assert persisted == seed
        assert db.order_problems(ids, seed=persisted) == db.order_problems(
            ids, seed=seed
        )


class TestLastIndex:
    def test_get_returns_none_when_never_set(self, test_db):
        assert db.get_last_index() is None

    def test_set_persists_value(self, test_db):
        db.set_last_index(5)

        assert db.get_last_index() == 5

    def test_zero_is_a_valid_value(self, test_db):
        db.set_last_index(0)

        assert db.get_last_index() == 0

    def test_set_overwrites_previous(self, test_db):
        db.set_last_index(1)
        db.set_last_index(2)

        rows = (
            db.get_db()
            .execute("SELECT value FROM settings WHERE key = 'last_index'")
            .fetchall()
        )

        assert len(rows) == 1
        assert db.get_last_index() == 2

    def test_coexists_with_shuffle_seed(self, test_db):
        db.set_last_index(3)
        db.new_shuffle_seed()

        assert db.get_last_index() == 3

    def test_ignores_other_settings_keys(self, test_db):
        db.new_shuffle_seed()

        assert db.get_last_index() is None
