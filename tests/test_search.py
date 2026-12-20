from typing import ClassVar

import pytest
from textual.app import App
from textual.widgets import Input, Label, ListView

from algoflex import search
from algoflex.search import SearchScreen
from algoflex.types import Level


# Test doubles and helper app
class FakeQuestion:
    def __init__(self, title: str, level: Level) -> None:
        self.title = title
        self.level = level


class FakeQuestions:
    ids: ClassVar = [1, 2, 3, 4]

    def __init__(self) -> None:
        self._questions = {
            1: FakeQuestion("Two Sum", Level.BREEZY),
            2: FakeQuestion("Valid Parentheses", Level.STEADY),
            3: FakeQuestion("Binary Search", Level.BREEZY),
            4: FakeQuestion("Merge Intervals", Level.EDGY),
        }

    def get(self, problem_id: int) -> FakeQuestion:
        return self._questions[problem_id]


class SearchApp(App):
    def __init__(self) -> None:
        self.result: int | None = None
        super().__init__()

    def on_mount(self) -> None:
        self.push_screen(
            SearchScreen(),
            callback=self._on_result,
        )

    def _on_result(self, result: int | None) -> None:
        self.result = result


# Fixtures and helpers
@pytest.fixture
def fake_questions(monkeypatch):
    questions = FakeQuestions()
    monkeypatch.setattr(search, "questions", questions)
    return questions


@pytest.fixture
def passed_problem_ids(monkeypatch):
    passed = {2}
    monkeypatch.setattr(search, "get_passed_problem_ids", lambda: passed)
    return passed


@pytest.fixture
def search_app(fake_questions, passed_problem_ids):
    return SearchApp()


async def apply_filter(pilot, app, value: str) -> ListView:
    """Set the search input to `value` and wait for the filter to settle.

    Returns the ListView so callers can assert on its children directly.
    """
    search_input = app.screen.query_one("#search", Input)
    search_input.value = value
    await pilot.pause()
    return app.screen.query_one("#results", ListView)


# Composition
class TestComposition:
    @pytest.mark.asyncio
    async def test_composes_search_input_and_results(self, search_app):
        async with search_app.run_test():
            assert search_app.screen.query_one("#search", Input)
            assert search_app.screen.query_one("#results", ListView)

    @pytest.mark.asyncio
    async def test_input_has_expected_placeholder(self, search_app):
        async with search_app.run_test():
            search_input = search_app.screen.query_one("#search", Input)

            assert search_input.placeholder == "Search problems..."


# Initial problem list
class TestProblemList:
    @pytest.mark.asyncio
    async def test_loads_all_problems(self, search_app):
        async with search_app.run_test():
            screen = search_app.screen
            results = screen.query_one("#results", ListView)

            assert len(screen.problems) == 4
            assert len(results.children) == 4

    @pytest.mark.asyncio
    async def test_builds_problem_data(self, search_app):
        async with search_app.run_test():
            assert search_app.screen.problems == [
                (" ", 1, "Two Sum", Level.BREEZY),
                ("✔", 2, "Valid Parentheses", Level.STEADY),
                (" ", 3, "Binary Search", Level.BREEZY),
                (" ", 4, "Merge Intervals", Level.EDGY),
            ]

    @pytest.mark.asyncio
    async def test_passed_problem_is_marked(self, search_app):
        async with search_app.run_test():
            results = search_app.screen.query_one("#results", ListView)
            labels = list(results.query(Label))

            assert len(labels) == 4
            assert str(labels[0].render()).startswith(" ")
            assert str(labels[1].render()).startswith("✔")

    @pytest.mark.asyncio
    async def test_each_result_uses_problem_id_as_widget_id(self, search_app):
        async with search_app.run_test():
            results = search_app.screen.query_one("#results", ListView)

            assert [item.id for item in results.children] == [
                "item-1",
                "item-2",
                "item-3",
                "item-4",
            ]

    @pytest.mark.parametrize(
        ("index", "expected_label"),
        [
            (0, "Breezy"),
            (1, "Steady"),
            (2, "Breezy"),
            (3, "Edgy"),
        ],
    )
    @pytest.mark.asyncio
    async def test_displays_level_label(self, search_app, index, expected_label):
        async with search_app.run_test():
            results = search_app.screen.query_one("#results", ListView)
            labels = list(results.query(Label))

            assert expected_label in str(labels[index].render())


# Filtering
class TestFiltering:
    @pytest.mark.asyncio
    async def test_filters_by_title(self, search_app):
        async with search_app.run_test() as pilot:
            results = await apply_filter(pilot, search_app, "binary")

            assert len(results.children) == 1
            assert results.children[0].id == "item-3"

    @pytest.mark.asyncio
    async def test_is_case_insensitive(self, search_app):
        async with search_app.run_test() as pilot:
            results = await apply_filter(pilot, search_app, "VALID PARENTHESES")

            assert len(results.children) == 1
            assert results.children[0].id == "item-2"

    @pytest.mark.asyncio
    async def test_strips_leading_and_trailing_whitespace(self, search_app):
        async with search_app.run_test() as pilot:
            results = await apply_filter(pilot, search_app, "   two sum   ")

            assert len(results.children) == 1
            assert results.children[0].id == "item-1"

    @pytest.mark.asyncio
    async def test_matches_partial_title(self, search_app):
        async with search_app.run_test() as pilot:
            results = await apply_filter(pilot, search_app, "search")

            assert len(results.children) == 1
            assert results.children[0].id == "item-3"

    @pytest.mark.parametrize(
        ("level", "expected_ids"),
        [
            (Level.BREEZY, {"item-1", "item-3"}),
            (Level.STEADY, {"item-2"}),
            (Level.EDGY, {"item-4"}),
        ],
    )
    @pytest.mark.asyncio
    async def test_filters_by_level_label(self, search_app, level, expected_ids):
        async with search_app.run_test() as pilot:
            results = await apply_filter(pilot, search_app, level.label)

            assert {item.id for item in results.children} == expected_ids

    @pytest.mark.asyncio
    async def test_level_filter_is_case_insensitive(self, search_app):
        async with search_app.run_test() as pilot:
            results = await apply_filter(pilot, search_app, Level.EDGY.label.upper())

            assert len(results.children) == 1
            assert results.children[0].id == "item-4"

    @pytest.mark.asyncio
    async def test_no_matches_returns_empty_results(self, search_app):
        async with search_app.run_test() as pilot:
            results = await apply_filter(pilot, search_app, "does not exist")

            assert len(results.children) == 0

    @pytest.mark.asyncio
    async def test_empty_query_restores_all_problems(self, search_app):
        async with search_app.run_test() as pilot:
            results = await apply_filter(pilot, search_app, "binary")
            assert len(results.children) == 1

            await apply_filter(pilot, search_app, "")

            assert len(results.children) == 4

    @pytest.mark.asyncio
    async def test_filtering_does_not_mutate_stored_problems(self, search_app):
        async with search_app.run_test() as pilot:
            screen = search_app.screen
            original = screen.problems.copy()

            await apply_filter(pilot, search_app, "binary")

            assert screen.problems == original


# Selection
class TestSelection:
    @pytest.mark.parametrize(
        ("index", "expected_result"),
        [
            (0, 1),
            (2, 3),
        ],
    )
    @pytest.mark.asyncio
    async def test_enter_dismisses_with_problem_id(
        self, search_app, index, expected_result
    ):
        async with search_app.run_test() as pilot:
            results = search_app.screen.query_one("#results", ListView)

            results.index = index
            results.focus()

            await pilot.press("enter")
            await pilot.pause()

            assert search_app.result == expected_result
            assert not isinstance(search_app.screen, SearchScreen)


# Dismissal
class TestDismissal:
    @pytest.mark.asyncio
    async def test_escape_dismisses_without_result(self, search_app):
        async with search_app.run_test() as pilot:
            assert isinstance(search_app.screen, SearchScreen)

            await pilot.press("escape")
            await pilot.pause()

            assert search_app.result is None
            assert not isinstance(search_app.screen, SearchScreen)
