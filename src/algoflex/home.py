from typing import ClassVar

from textual.app import App, ComposeResult
from textual.binding import Binding, BindingType
from textual.containers import Grid, Vertical, VerticalScroll
from textual.reactive import reactive
from textual.widgets import Footer, Markdown, Static

from algoflex.attempt import AttemptScreen
from algoflex.custom_widgets import Problem, Title
from algoflex.dashboard import Dashboard
from algoflex.db import (
    get_best_attempts,
    get_draft,
    get_last_index,
    get_problem_pass_ratio,
    get_recent_attempts,
    get_shuffle_seed,
    new_shuffle_seed,
    order_problems,
    set_last_index,
)
from algoflex.questions import questions
from algoflex.search import SearchScreen
from algoflex.types import Language, Level, Question, RunStatus
from algoflex.utils import fmt_secs, time_ago


class StatScreen(Vertical):
    DEFAULT_CSS = """
    Grid {
        grid-size: 4 2;
        grid-columns: 2fr 5fr 5fr 2fr;
        background: $boost;
        align-vertical: middle;
        padding-left: 2;
        margin: 1 0;
    }

    #passed, #last_attempt, #best_attempt {
        color: $primary;
    }
    """

    def compose(self):
        with Grid():
            yield Static("[b]Passed[/]")
            yield Static("[b]Best attempt[/]")
            yield Static("[b]Last attempt[/]")
            yield Static("[b]Level[/]")

            yield Static("0/0", id="passed")
            yield Static("...", id="best_attempt")
            yield Static("...", id="last_attempt")
            yield Static("...", id="level")


class HomeScreen(App):
    BINDINGS: ClassVar[list[BindingType]] = [
        Binding("a", "attempt", "attempt", tooltip="Attempt this question"),
        Binding("p", "previous", "previous", tooltip="Previous question"),
        Binding("n", "next", "next", tooltip="Next question"),
        Binding("s", "search", "search", tooltip="Search for a question"),
        Binding("ctrl+s", "shuffle", "shuffle", tooltip="Shuffle questions"),
        Binding("d", "show_dashboard", "dashboard", tooltip="Show dashboard"),
        Binding("escape", "hide_dashboard", description="hide dashboard"),
    ]

    DEFAULT_CSS = """
    HomeScreen {
        Problem {
            &>*{ max-width: 100; }
            align: center middle;
            margin-top: 1;
        }
        StatScreen {
            height: 7;
            &>* {max-width: 100; }
            align: center middle;
        }
    }

    Screen {
        layers: dashboard;
    }
    """

    LEVEL_COLORS: ClassVar[dict[Level, str]] = {
        Level.BREEZY: "green 90%",
        Level.STEADY: "orange 70%",
        Level.EDGY: "red 70%",
    }

    index: reactive[int] = reactive(0, bindings=True, always_update=True)
    show_dashboard: reactive[bool] = reactive(False)

    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        self._widgets_ready = False

        self.problems = order_problems(list(questions.ids), seed=get_shuffle_seed())
        last = get_last_index()
        self.index = last if last is not None and 0 <= last < len(self.problems) else 0

    @property
    def question(self) -> Question:
        id = self.problems[self.index]
        return questions.get(id)

    @property
    def problems_count(self) -> int:
        return len(self.problems)

    def compose(self) -> ComposeResult:
        yield Title()
        with VerticalScroll():
            yield Dashboard().data_bind(HomeScreen.show_dashboard)
            yield Problem(self.question.markdown)
            yield StatScreen()
        yield Footer()

    def on_mount(self) -> None:
        self.passed = self.query_one("#passed", Static)
        self.last = self.query_one("#last_attempt", Static)
        self.best = self.query_one("#best_attempt", Static)
        self.level = self.query_one("#level", Static)
        self.problem = self.query_one(Problem)
        self.markdown = self.problem.query_one(Markdown)

        self.update_problem_view()
        self._widgets_ready = True

    def watch_index(self) -> None:
        if not self._widgets_ready:
            return
        self.update_problem_view()
        set_last_index(self.index)

    def get_problem_details(self) -> tuple:
        markdown, level = self.question.markdown, self.question.level
        passed, total = get_problem_pass_ratio(self.question.id)
        last_attempts = get_recent_attempts(n=1, problem_id=self.question.id)
        best_attempts = get_best_attempts(n=1, problem_id=self.question.id)

        last = best = "..."

        if last_attempts:
            row = last_attempts[0]
            last = f"{RunStatus(row['status']).icon} {fmt_secs(row['elapsed'])} ({time_ago(row['created_at'])})"

        if best_attempts:
            row = best_attempts[0]
            best = f"{RunStatus.PASSED.icon} {fmt_secs(row['elapsed'])} ({time_ago(row['created_at'])})"

        return markdown, level, passed, total, last, best

    def update_problem_view(self) -> None:
        markdown, level, passed, total, last, best = self.get_problem_details()
        self.markdown.update(markdown)
        self.problem.scroll_home()
        self.level.update(f"[{level.color}]{level.label}[/]")

        self.passed.update(f"{passed!s}/{total!s}")
        self.last.update(f"{last}")
        self.best.update(f"{best}")

    def watch_show_dashboard(self, show_dashboard) -> None:
        dashboard = self.query_one(Dashboard)
        dashboard.set_class(show_dashboard, "-visible")
        self.refresh_bindings()

    def action_attempt(self) -> None:
        if self.show_dashboard:
            self.show_dashboard = False

        def update(_id):
            self.update_problem_view()

        language = self.question.languages[0]
        recent = get_recent_attempts(n=1)

        if recent and Language(recent[0]["lang_id"]) in self.question.languages:
            language = Language(recent[0]["lang_id"])

        draft = get_draft(problem_id=self.question.id, lang_id=language)
        self.push_screen(AttemptScreen(self.question, language, draft), update)

    def action_next(self) -> None:
        if self.show_dashboard:
            self.show_dashboard = False
        if self.index + 1 < self.problems_count:
            self.index += 1

    def action_previous(self) -> None:
        if self.show_dashboard:
            self.show_dashboard = False
        if self.index > 0:
            self.index -= 1

    def action_search(self) -> None:
        def on_close(result):
            if result is None:
                return
            if result in self.problems:
                self.index = self.problems.index(result)

        if self.show_dashboard:
            self.show_dashboard = False
        self.push_screen(SearchScreen(), on_close)

    def action_shuffle(self) -> None:
        if self.show_dashboard:
            self.show_dashboard = False

        self.problems = order_problems(self.problems, seed=new_shuffle_seed())
        self.index = 0

    def action_show_dashboard(self) -> None:
        self.show_dashboard = True

    def action_hide_dashboard(self) -> None:
        self.show_dashboard = False

    def check_action(self, action: str, parameters: tuple) -> bool | None:
        """
        Returns:
            True  - show footer key active
            False - hide footer key
            None  - show footer key disabled
        """
        if self.screen.id != "_default" and action in {
            "attempt",
            "next",
            "previous",
            "search",
            "shuffle",
            "show_dashboard",
            "hide_dashboard",
        }:
            return False

        if action == "show_dashboard":
            return not self.show_dashboard

        if action == "hide_dashboard":
            return self.show_dashboard

        if self.index == self.problems_count - 1 and action == "next":
            return None

        if self.index == 0 and action == "previous":
            return None

        return True
