#!/usr/bin/env python3
"""Claude Code PreToolUse hook.

Blocks file-tool edits to locked files, blocks shell commands whose text shows that they
could write a locked file, and blocks the agent from running the gate's owner-only
commands. Exit 0 = allow, exit 2 = block (the message goes back to Claude).

This is a speed bump with a clear message, not a wall. The shell check reads the text of a
command. It cannot see what a script file, a build step or a program does when it runs,
and a name that is put together at run time is not in the text. The gate's hash check is
what catches changes made by any route.
"""
import json
import os
import posixpath
import re
import sys
from pathlib import Path

FALLBACK_BLOCKED = [".claude/**", "tools/gate/**", "tools/guard/**"]
OWNER_ONLY = re.compile(r"gate\.py[\"']?(?=\s)[^\n;&|]*\s(lock|unlock|report)\b")
TRUSTED_FOLDER = "gate-trusted"
# The one command that may start a locked script outside tools/gate (Phase 5, D-054). The gate
# runs the same one. -P: Python does not look for modules beside the script, where a file that is
# not locked could stand.
UNITY_TESTS = "python -P integrations/unity/run_tests.py"


def glob_to_regex(pattern):
    out, i = "", 0
    while i < len(pattern):
        if pattern[i:i + 3] == "**/":
            out, i = out + "(?:.*/)?", i + 3
        elif pattern[i:i + 2] == "**":
            out, i = out + ".*", i + 2
        elif pattern[i] == "*":
            out, i = out + "[^/]*", i + 1
        else:
            out, i = out + re.escape(pattern[i]), i + 1
    return re.compile("^" + out + "$", re.IGNORECASE)


def block(message):
    print(message, file=sys.stderr)
    return 2


def read_json(path, default):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return default


def protection(data):
    """(project folder, case-folded names of the locked files, always-blocked patterns)."""
    root = Path(os.environ.get("CLAUDE_PROJECT_DIR") or data.get("cwd") or ".").resolve()
    config = read_json(root / "tools" / "gate" / "gate.json", {})
    lock = read_json(root / "tools" / "gate" / "protected.lock.json", {})
    return (root, {name.casefold() for name in lock.get("files", {})},
            config.get("always_blocked") or FALLBACK_BLOCKED)


# ---------------------------------------------------------------- shell commands
#
# The guard cannot see what a shell command will do. It can only read its text. The rules:
#   S1  Output redirected into a protected file is refused.
#   S2  A command line that names a protected file may use it only in commands that are
#       known not to write file contents. Any other command in it is refused if it names
#       the file itself, sits in the same pipeline as a command that does, or uses a
#       variable or a command substitution while a word of the line names the file (the
#       name may reach it that way).
#   S3  A copy, move, delete or unpack is refused if it names a folder holding protected
#       files, sits in the same pipeline as a command that does, or uses a variable or a
#       command substitution while an unquoted word of the line names such a folder.
#   S4  A git command that rewrites working files is refused, unless every path it names
#       stands after "--" and none of them is protected.
# "Protected" is what the file tools are refused: the files of the lock and the
# always-blocked folders. A path is read against the folder the command runs in. Where the
# text does not make that folder certain (a "cd" that is not the first command, a
# variable), a relative name counts if it could be the tail of a protected path.

PREFIX_WORDS = frozenset(
    "if then else elif elseif do while until time ! command builtin exec env nohup nice "
    "sudo call xargs try catch finally".split())
READ_ONLY = frozenset("""
    cat type head tail nl od wc cut tr jq grep egrep fgrep rg findstr select-string
    sls get-content gc ls dir get-childitem gci get-item gi test-path resolve-path stat
    file du sha1sum sha256sum sha512sum md5sum cksum get-filehash diff cmp fc comp
    compare-object echo printf write-output write-host cd chdir pushd popd set-location sl
    push-location pop-location pwd test [ [[ true false exit return sleep set export unset
    local declare for foreach case function done fi esac select-object select where-object
    sort-object measure-object format-table ft format-list fl out-string
    out-null out-host basename dirname realpath cygpath tac rev column paste comm seq
    date which where get-command gcm get-date get-location gl split-path join-path
    convertfrom-json convertto-json hexdump strings expr nproc uname whoami hostname
    mkdir md""".split())  # mkdir makes folders only: it cannot change a file
# These write only the file they are given as an argument, never one that is piped in.
ARGUMENT_WRITERS = frozenset("tee tee-object out-file".split())
MOVERS = frozenset("cd chdir pushd popd set-location sl push-location pop-location".split())
GIT_READ = frozenset("""
    diff log show status blame ls-files ls-tree cat-file rev-parse rev-list hash-object grep
    describe add commit diff-tree diff-index diff-files check-ignore check-attr shortlog
    whatchanged count-objects branch tag remote fetch ls-remote version help""".split())
GIT_TREE = frozenset("""
    checkout restore switch reset stash clean merge rebase pull cherry-pick revert am apply
    mv rm read-tree checkout-index bisect""".split())
CARGO_READ = frozenset("""
    build b check c clippy test t bench doc tree metadata info search locate-project
    pkgid read-manifest verify-project fetch clean version""".split())
TREE_WRITERS = frozenset("""
    rm rmdir rd del erase mv move ren rename cp copy xcopy robocopy rsync install ln mklink
    tar unzip 7z remove-item ri move-item mi rename-item rni copy-item cpi expand-archive
    """.split())
# Commands that run the text they are given as another command.
RUNNERS = frozenset("""
    cmd bash sh zsh dash powershell pwsh wsl busybox eval start start-process saps
    invoke-expression iex invoke-command icm""".split())
# Signs that a command runs somewhere else than the command line does: a folder option, or
# a change of folder inside quoted code.
FOLDER_OPTION = re.compile(r"-C|(?i:--?(?:cwd|chdir|directory|workingdirectory|wd))(?:[=:].*)?")
INNER_MOVE = re.compile(r"(?<![\w-])(?:cd|chdir|pushd|set-location|sl|push-location)(?![\w-])",
                        re.IGNORECASE)
FIND_ACTS = frozenset("-delete -exec -execdir -ok -okdir -fprint -fprint0 -fprintf -fls".split())

# A variable inside a word ($name, $env:name, $1, $?, %name%, %c, !name!), and a variable
# or a wildcard (* and ?).
VARIABLE = re.compile(r"\$(?:env:)?[a-z_][a-z0-9_]*|\$[*@#?_0-9]?|%%?[a-z~][a-z0-9_]*%?"
                      r"|![a-z_][a-z0-9_]*!", re.IGNORECASE)
WILD = re.compile(VARIABLE.pattern + r"|[*?]+", re.IGNORECASE)
RUN = re.compile(r"[^\s\"'`;|&<>()\[\],=]+")
HEREDOC = re.compile(r"(?<!<)<<-?[ \t]*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1")
HERE_STRING = re.compile(r"@(['\"])[ \t]*\r?\n(.*?)\r?\n[ \t]*\1@", re.S)


def cut_here_documents(text, powershell):
    """Take here-document bodies out of the command line. Each leaves a marker word behind,
    so the body stays with the command that reads it and is not split into commands."""
    bodies = []

    def keep(body):
        bodies.append(body)
        return f" \x00{len(bodies) - 1}\x00 "

    if powershell:
        return HERE_STRING.sub(lambda found: keep(found.group(2)), text), bodies
    start = 0
    while True:
        found = HEREDOC.search(text, start)
        if not found:
            return text, bodies
        line_end = text.find("\n", found.end())
        last = re.compile(r"^[ \t]*" + re.escape(found.group(2)) + r"[ \t]*$", re.M)
        closing = last.search(text, line_end + 1) if line_end >= 0 else None
        if not closing:  # no closing line: not a here-document, so it is read as commands
            start = found.end()
            continue
        marker = keep(text[line_end + 1:closing.start()])
        text = text[:found.start()] + marker + text[found.end():line_end] + text[closing.end():]
        start = found.start() + len(marker)


def lex(text, powershell, bodies):
    """Split a command line into simple commands. Each is a dict:
      words, quoted   the words, and for each whether it began with a quote
      redirects       the words that follow '>'
      data            here-document bodies
      pipe            a number shared by the commands of one pipeline
      subst           it sits inside ( ), $( ) or backticks, or feeds from one
      called          it follows a lone '&' (PowerShell's call operator)
      after           the separator that ended it ("" at the end of the line)
      opens           "(" follows its last word directly: a call such as $f.Delete()
      opaque          it has a command substitution inside double quotes, which is not split
    Quotes and escapes are resolved the way the shell does, well enough to find command
    names and path-like words. A backslash before a letter is kept: it may be a Windows path.
    """
    escape = "`" if powershell else "\\"
    commands, pipe = [], 0

    def new(subst=False, called=False):
        commands.append({"words": [], "quoted": [], "redirects": [], "data": [], "pipe": pipe,
                         "subst": subst, "called": called, "opaque": False, "after": "",
                         "opens": False})

    new()
    word, was_quoted, quote, redirect = None, False, None, False

    def end_word():
        nonlocal word, was_quoted, redirect
        if word is not None:
            marker = re.fullmatch("\x00(\\d+)\x00", word)
            if marker:
                commands[-1]["data"].append(bodies[int(marker.group(1))])
            elif redirect:
                commands[-1]["redirects"].append(word)
                redirect = False
            else:
                commands[-1]["words"].append(word)
                commands[-1]["quoted"].append(was_quoted)
        word, was_quoted = None, False

    def end_command(after, subst=False):
        nonlocal pipe, redirect
        commands[-1]["after"] = after
        commands[-1]["opens"] = after == "(" and word is not None
        end_word()
        redirect = False
        commands[-1]["subst"] = commands[-1]["subst"] or subst
        if after != "|":
            pipe += 1
        new(subst, called=after == "&")

    i, n = 0, len(text)
    while i < n:
        c = text[i]
        nxt = text[i + 1:i + 2]
        if quote == "'":
            if c == "'":
                quote = None
            else:
                word += c
        elif quote == '"':
            if c == escape and nxt and (powershell or nxt in '"$`\\'):
                word += nxt
                i += 1
            elif c == '"':
                quote = None
            else:
                if (c == "`" and not powershell) or (c == "$" and nxt == "("):
                    commands[-1]["opaque"] = True
                word += c
        elif c == escape and nxt:
            if nxt in "\r\n":  # a line that continues
                if text[i + 1:i + 3] == "\r\n":
                    i += 1
            elif powershell or not (nxt.isalnum() or nxt in "._-\\"):
                word = (word or "") + nxt
            else:
                word = (word or "") + c + nxt
            i += 1
        elif c in "'\"":
            quote = c
            if word is None:
                word, was_quoted = "", True
        elif c in " \t":
            end_word()
        elif c in "\r\n;{}":
            end_command(c)
        elif c in "()" or (c == "`" and not powershell):
            end_command(c, subst=True)
        elif c == "|":
            if nxt == "|":
                end_command("||")
                i += 1
            else:
                end_command("|")
        elif c == "&":
            if nxt == "&":
                end_command("&&")
                i += 1
            elif nxt == ">":  # &> file
                end_word()
                redirect = True
                i += 2 if text[i + 2:i + 3] == ">" else 1
            else:
                end_command("&")
        elif c == ">":
            if word is not None and not was_quoted and (word.isdigit() or word == "*"):
                word = None  # the stream number of 2> or *>
            end_word()
            redirect = True
            while text[i + 1:i + 2] in (">", "|"):
                i += 1
            if text[i + 1:i + 2] == "&":
                i += 1
                before = i
                while text[i + 1:i + 2].isdigit() or text[i + 1:i + 2] == "-":
                    i += 1
                if i > before:  # 2>&1, >&2, >&-: a copy of a stream, not a file
                    redirect = False
        elif c == "<":
            end_word()
        else:
            word = (word or "") + c
        i += 1
    end_command("")
    return [c for c in commands if c["words"] or c["redirects"] or c["data"]]


def verb_of(words):
    """(command name, the words after it, its index) of a simple command. The name is lower
    case, without folder and extension. Keywords, wrappers and assignments in front of it
    are skipped; the name is "" if nothing is left."""
    i = 0
    while i < len(words):
        low = words[i].casefold()
        if low in PREFIX_WORDS:
            i += 1
            while i < len(words) and words[i].startswith("-"):  # the wrapper's own options
                i += 1
        elif re.fullmatch(r"\$?[a-z_][\w:.]*\+?=.*", low, re.S):  # NAME=value
            i += 1
        elif low.startswith("$") and words[i + 1:i + 2] in (["="], ["+="], ["-="]):  # $name = ...
            i += 2
        else:
            break
    if i >= len(words):
        return "", [], i
    name = words[i].replace("\\", "/").casefold().rsplit("/", 1)[-1]
    return re.sub(r"\.(exe|cmd|bat|com)$", "", name), words[i + 1:], i


def git_parts(rest):
    """(subcommand, its arguments, the folder given with -C or None) of a git command."""
    directory, i = None, 0
    while i < len(rest):
        word = rest[i]
        if word == "-C" and i + 1 < len(rest):
            directory, i = rest[i + 1], i + 2
        elif word in ("-c", "--git-dir", "--work-tree", "--namespace", "--exec-path") \
                and i + 1 < len(rest):
            i += 2
        elif word.startswith("-"):
            i += 1
        else:
            return word.casefold(), rest[i + 1:], directory
    return "", [], directory


def runs_of(text):
    """The path-like pieces of a word. A quoted program or a list holds several. A word with
    a backslash or a caret is also read without them: bash and cmd drop them as escapes."""
    runs = RUN.findall(text)
    for plain in (text.replace("^", ""), re.sub(r"\\(?=[\w.-])", "", text)):
        if plain != text:
            runs += RUN.findall(plain)
    return runs


def to_regex(text):
    out, at = "", 0
    for found in WILD.finditer(text):
        out += re.escape(text[at:found.start()]) + ".*"
        at = found.end()
    return re.compile(out + re.escape(text[at:]), re.S)


class Paths:
    """What is protected, and how a word of a command is read against it."""

    def __init__(self, root, cwd, locked, always):
        self.root = root.as_posix().rstrip("/")
        self.key = self.root.casefold()
        self.windows = bool(re.match(r"[A-Za-z]:/", self.root))
        self.files = set(locked)
        self.seen = {}  # folders already looked up in the file system
        self.always = [glob_to_regex(pattern) for pattern in always]
        self.always_dirs = [d for d in (p.split("*")[0].rstrip("/").casefold() for p in always)
                            if d]
        # The names that patterns and tails are compared with: the files of the lock, and
        # what is in the always-blocked folders today.
        self.known = set(self.files)
        for folder in self.always_dirs:
            for here, _, names in os.walk(self.root + "/" + folder):
                rel = here.replace("\\", "/")[len(self.root) + 1:].casefold()
                self.known.update(rel + "/" + name.casefold() for name in names)
        self.dirs = set()
        for name in list(self.files) + [d + "/x" for d in self.always_dirs]:
            parts = name.split("/")
            self.dirs.update("/".join(parts[:i]) for i in range(1, len(parts)))
        self.base = self.resolve(str(cwd).replace("\\", "/"), None) if cwd else None

    def real(self, path):
        """The path as the file system has it: links and short names resolved, as far as
        the path exists. The project folder is resolved the same way, so that both agree."""
        try:
            if os.path.lexists(path):
                return os.path.realpath(path).replace("\\", "/")
            head, tail = posixpath.split(path)
            if head not in self.seen:
                self.seen[head] = os.path.realpath(head).replace("\\", "/") if head else head
            return posixpath.join(self.seen[head], tail)
        except (OSError, ValueError):
            return path

    def resolve(self, text, base):
        """A path as an absolute, normalised posix path; the part before its first wildcard
        is resolved in the file system. None if it is relative and the folder it is
        relative to is not known."""
        if self.windows:  # /d/x, /mnt/d/x and /cygdrive/d/x are d:/x
            text = re.sub(r"^/(?:mnt/|cygdrive/)?([A-Za-z])(?=/|$)", r"\1:", text)
            if re.fullmatch(r"[A-Za-z]:", text):
                text += "/"
        if text.startswith("~"):
            text = os.path.expanduser(text).replace("\\", "/")
        if not (text.startswith("/") or re.match(r"[A-Za-z]:/", text)):
            if base is None:
                return None
            text = posixpath.join(base, text)
        text = posixpath.normpath(text)
        found = WILD.search(text)
        if not found:
            return self.real(text)
        cut = text.rfind("/", 0, found.start())
        return text if cut < 0 else self.real(text[:cut + 1]).rstrip("/") + text[cut:]

    def inside(self, path):
        """The path relative to the project, case-folded ("" is the project folder itself).
        None if the path is outside the project."""
        low = path.casefold()
        if low == self.key:
            return ""
        return low[len(self.key) + 1:] if low.startswith(self.key + "/") else None

    def kind(self, rel):
        if rel in self.files or any(pattern.match(rel) for pattern in self.always):
            return "file"
        return "dir" if rel == "" or rel in self.dirs else None

    def spelling(self, rel):
        return self.key + "/" + rel if rel else self.key

    def tails(self, rel):
        parts = self.spelling(rel).split("/")
        return ["/".join(parts[i:]) for i in range(len(parts))]

    def classify(self, word, base, code=False):
        """'file' if the word may name a protected file, 'dir' if it may name a folder that
        holds one, else None. base is the folder the command runs in, or None if unknown.
        code: the word comes from inside quotes or a here-document, where "*" is more
        often arithmetic than a wildcard; there a pattern counts only if it looks like a path."""
        text = re.sub(r"^-+[A-Za-z-]+:", "", word.replace("\\", "/"))  # PowerShell -Path:x
        text = re.sub(r"^//[?.]/", "", text)  # \\?\D:\x is D:\x
        if base is not None:  # the working folder under its shell names
            text = re.sub(r"^(?:\$pwd|%cd%)(?=/|$)", lambda _: base, text, flags=re.IGNORECASE)
        if not text or text.startswith("-") or "://" in text:
            return None
        if not WILD.search(text):
            path = self.resolve(text, base)
            if path is not None:
                rel = self.inside(path)
                return None if rel is None else self.kind(rel)
            # The folder is not known: could the word be the tail of a protected path?
            name = "/".join(p for p in text.casefold().split("/") if p not in ("", ".", ".."))
            if not name:
                return "dir"
            if any(name in self.tails(rel) for rel in self.known):
                return "file"
            if self.below_always(name):
                return "file"
            return "dir" if any(name in self.tails(rel) for rel in self.dirs | {""}) else None
        if not re.search(r"[A-Za-z0-9*?]", VARIABLE.sub("", text)):
            return None  # nothing but variables, such as $f: what it holds is not in the text
        if code and not re.search(r"/|\.[A-Za-z0-9]", text):
            return None
        path = None if VARIABLE.match(text) else self.resolve(text, base)
        if path is not None and not WILD.search(path):  # "x*/.." is the folder itself
            rel = self.inside(path)
            return None if rel is None else self.kind(rel)
        if path is not None:  # a pattern below a known folder: compare whole paths
            pattern = to_regex(path.casefold())
            spell = lambda rel: [self.spelling(rel)]
            head = path.casefold()[:WILD.search(path).start()]
            if any(head.startswith(self.spelling(d) + "/") for d in self.always_dirs):
                return "file"  # any name in an always-blocked folder, also a new one
        else:  # a variable in front, or an unknown folder: compare tails
            tail = re.sub(r"^(\.\.?/)+", "", text.casefold())
            pattern = to_regex(tail)
            spell = self.tails
            lead = VARIABLE.sub("", tail, count=1).lstrip("/") if VARIABLE.match(tail) else tail
            found = WILD.search(lead)
            if self.below_always(lead[:found.start()] if found else lead):
                return "file"
        if any(pattern.fullmatch(s) for rel in self.known for s in spell(rel)):
            return "file"
        if any(pattern.fullmatch(s) for rel in self.dirs | {""} for s in spell(rel)):
            return "dir"
        return None

    def below_always(self, name):
        """True if a relative name, read from an unknown folder, may lie in an always-blocked
        folder: it starts with the tail of one."""
        return any(name.startswith(tail + "/")
                   for folder in self.always_dirs for tail in self.tails(folder))

    def named(self, command, base):
        """What a simple command may name, as four lists: the protected files; the folders
        holding protected files; those of the files that stand in its words (not in a
        here-document); those of the folders that stand in unquoted words."""
        files, dirs, word_files, plain_dirs = [], [], [], []
        pieces = []  # (text, where it stands: "plain", "quoted" or "data")
        for text, quoted in zip(command["words"], command["quoted"]):
            where = "quoted" if quoted or " " in text else "plain"
            if " " in text:
                pieces.append((text, where))  # a whole path with a blank in it
            pieces.extend((run, where) for run in runs_of(text))
        for text in command["redirects"]:
            pieces.extend((run, "plain") for run in [text] + runs_of(text))
        for text in command["data"]:
            pieces.extend((run, "data") for run in runs_of(text))
        for piece, where in pieces:
            kind = self.classify(piece, base, code=where != "plain")
            if kind == "file":
                files.append(piece)
                if where != "data":
                    word_files.append(piece)
            elif kind == "dir":
                dirs.append(piece)
                if where == "plain":
                    plain_dirs.append(piece)
        return files, dirs, word_files, plain_dirs

    def tree_is_clear(self, base):
        """True if git, run in this folder, works on a tree that holds no protected file:
        a folder outside the project, or a separate clone below it."""
        path = base
        while True:
            rel = self.inside(path)
            if rel is None:
                return True
            if rel == "":
                return False
            if os.path.exists(path + "/.git"):
                return not any(name.startswith(rel + "/")
                               for name in list(self.files) + [d + "/" for d in self.always_dirs])
            path = posixpath.dirname(path)


def reads_only(command, powershell, paths):
    """True if a simple command is one that is known not to write files."""
    if command["opaque"]:
        return False
    name, rest, start = verb_of(command["words"])
    low = [word.casefold() for word in rest]
    if not name:
        return True  # only keywords or assignments
    if powershell and not command["called"] and all(command["quoted"][start:]):
        return True  # string literals: a value, not a call
    if not re.search(r"[a-z0-9\[]", name):
        return not rest  # what is left of "$(" and "@("
    if command["opens"] and re.match(r"[$.]", name):
        return False  # a call on an object: $f.Delete( ... ), (Get-Item x).Delete( ... )
    if name.startswith("$"):
        return not rest or low[0] == "in"  # "$c in ...", or a variable alone; not "$tool x"
    if re.fullmatch(r"\.[a-z_][\w.]*", name):
        return not rest  # (command).Property
    if name == "foreach-object":
        return not rest  # with a script block only; the block is read as commands of its own
    if name == "uniq":
        names = [arg for arg in low if arg == "-" or not arg.startswith("-")]
        return len(names) <= 1  # uniq writes to a second name
    if name == "git":
        sub, args, _ = git_parts(rest)
        if any(arg.startswith("--output") for arg in args):
            return False
        if sub == "apply":
            return any(arg in ("--check", "--stat", "--numstat", "--summary") for arg in args)
        if sub == "stash":
            return args[:1] in (["list"], ["show"])
        return sub in GIT_READ
    if re.fullmatch(r"py|python[\d.]*", name):  # only the gate's two scripts
        script = next((word for word in rest if not word.startswith("-")), "")
        path = paths.resolve(script.replace("\\", "/"), paths.base) if script else None
        return path is not None and paths.inside(path) in ("tools/gate/gate.py",
                                                           "tools/gate/selftest.py")
    if name == "cargo":
        args = [arg for arg in low if not arg.startswith("+")]
        sub = next((arg for arg in args if not arg.startswith("-")), "")
        if "--fix" in args:
            return False
        return "--check" in args if sub == "fmt" else (not sub or sub in CARGO_READ)
    if name == "find":
        return not any(arg in FIND_ACTS for arg in low)
    if name == "sort":
        return not any(arg.startswith(("-o", "--output")) for arg in low)
    if name == "certutil":
        return "-hashfile" in low
    return name in READ_ONLY


def tree_writer(command):
    """The copy, move, delete or unpack command inside a simple command, or None."""
    name, rest, _ = verb_of(command["words"])
    if name in TREE_WRITERS:
        return name
    acts = [word.casefold() for word in rest if word.casefold() in FIND_ACTS]
    if name == "find" and acts:
        return "find " + acts[0]
    if name in RUNNERS:
        for text in rest + command["data"]:
            for run in runs_of(text):
                if run.casefold() in TREE_WRITERS:
                    return name + " ... " + run
    return None


def folder_of(command, paths, git_elsewhere):
    """The folder a simple command runs in, or None if unknown. It is the command line's
    folder, except: git names its folder with -C; any other command with a folder option,
    or with a change of folder inside quoted code or a here-document, runs somewhere the
    guard does not work out."""
    name, rest, start = verb_of(command["words"])
    if name == "git":
        if git_elsewhere or any(arg.startswith(("--work-tree", "--git-dir")) for arg in rest):
            return None  # the tree it works on is not the folder it runs in
        directory = git_parts(rest)[2]
        if directory is None:
            return paths.base
        if WILD.search(directory):
            return None
        return paths.resolve(directory.replace("\\", "/"), paths.base)
    if name in MOVERS:
        return paths.base
    if any(FOLDER_OPTION.fullmatch(word) for word in rest):
        return None
    code = [word for word, quoted in zip(command["words"], command["quoted"])
            if quoted or " " in word] + command["data"]
    return None if any(INNER_MOVE.search(text) for text in code) else paths.base


def git_rewrites(command, paths, base):
    """Why a git command could rewrite protected working files, or None."""
    name, rest, _ = verb_of(command["words"])
    if name != "git":
        return None
    sub, args, _ = git_parts(rest)
    if sub not in GIT_TREE:
        return None
    if base is not None and paths.tree_is_clear(base):
        return None
    low = [arg.casefold() for arg in args]
    if sub in ("checkout", "switch") and len(args) == 2 \
            and args[0] in ("-b", "-B", "-c", "-C", "--orphan"):
        return None  # a new branch at the current commit
    if sub == "reset" and not any(arg in ("--hard", "--merge", "--keep") for arg in low):
        return None  # moves the branch or the index, not the files
    if sub == "stash" and low[:1] in (["list"], ["show"], ["drop"], ["clear"], ["create"], ["store"]):
        return None
    if sub == "clean" and any(arg == "--dry-run" or re.fullmatch(r"-[a-z]*n[a-z]*", arg)
                              for arg in low):
        return None
    if sub == "rm" and "--cached" in low:
        return None
    if sub == "apply" and any(arg in ("--check", "--stat", "--numstat", "--summary") for arg in low):
        return None
    if sub == "restore" and ("--staged" in low or "-S" in args) \
            and not ("--worktree" in low or "-W" in args):
        return None
    if sub in ("checkout", "restore", "rm", "mv", "clean"):
        if "--" in args:
            named = args[args.index("--") + 1:]
        elif sub == "checkout":
            named = []  # without "--" a word may be a commit as well as a path
        else:
            named = [arg for arg in args if not arg.startswith("-")]
        if named and not any(arg.startswith(":") or paths.classify(arg, base) for arg in named):
            return None
    return (f"'git {sub}' can rewrite working files, and the text does not show that no locked "
            "file is among them (give the paths after '--'; a change of the whole tree is the "
            "user's to make)")


def shell_write(tool, command, cwd, root, locked, always):
    """Why a shell command is refused, or None. It reads the text of the command only."""
    powershell = tool == "PowerShell"
    paths = Paths(root, cwd, locked, always)
    text = re.sub(r"(?<=[\w./\\$-])\{[^{}\s]*\}", "*", command)  # a{b,c} and ${name}
    text = re.sub(r"(?<![\w$])\{\}", "*", text)  # the {} of find and xargs: any name
    text, bodies = cut_here_documents(text, powershell)
    commands = lex(text, powershell, bodies)

    # The folder the command runs in. It is certain only if nothing changes it, or if the
    # one change is the first command, is not inside ( ), is followed by "&&", ";" or a new
    # line, and its target is a folder that exists.
    movers = [i for i, c in enumerate(commands) if verb_of(c["words"])[0] in MOVERS]
    if movers == [0] and not commands[0]["subst"] \
            and commands[0]["after"] in ("&&", ";", "\n", "\r", ""):
        target = [word for word in verb_of(commands[0]["words"])[1]
                  if not re.fullmatch(r"-\w+|/d", word, re.IGNORECASE)]
        path = None
        if len(target) == 1 and not WILD.search(target[0]):
            path = paths.resolve(target[0].replace("\\", "/"), paths.base)
        paths.base = path if path is not None and os.path.isdir(path) else None
    elif movers:
        paths.base = None

    git_elsewhere = bool(re.search(r"GIT_(?:WORK_TREE|DIR)", command, re.IGNORECASE))
    bases = [folder_of(c, paths, git_elsewhere) for c in commands]
    named = [paths.named(c, base) for c, base in zip(commands, bases)]
    same_pipe = lambda c: [n for other, n in zip(commands, named) if other["pipe"] == c["pipe"]]

    for c, base in zip(commands, bases):  # S1
        for target in c["redirects"]:
            for piece in [target] + runs_of(target):
                if paths.classify(piece, base) == "file":
                    return f"the command redirects output into {piece}, a protected file"

    uses = [c["subst"] or any(VARIABLE.search(t) for t in c["words"] + c["redirects"] + c["data"])
            for c in commands]

    first = next((n[0][0] for n in named if n[0]), None)
    if first:  # S2
        carried = any(n[2] for n in named)  # named in a word: a variable can carry the name
        for c, n, variable in zip(commands, named, uses):
            if reads_only(c, powershell, paths):
                continue
            verb = verb_of(c["words"])[0] or (c["words"] or ["?"])[0]
            piped = verb not in ARGUMENT_WRITERS and any(m[0] for m in same_pipe(c))
            if n[0] or (variable and carried) or piped:
                return (f"the command names {(n[0] or [first])[0]}, a protected file, and "
                        f"'{verb}' is not one of the commands the guard knows to be read-only")

    anywhere = [d for c, n in zip(commands, named)
                if verb_of(c["words"])[0] not in MOVERS for d in n[3]]
    for c, variable in zip(commands, uses):  # S3
        writer = tree_writer(c)
        folders = [d for n in same_pipe(c) for d in n[1]] or (anywhere if variable else [])
        if writer and folders:
            return (f"'{writer}' is used on {folders[0]}, a folder that holds protected files "
                    "(name the files in full, not the folder)")

    for c, base in zip(commands, bases):  # S4
        why = git_rewrites(c, paths, base)
        if why:
            return why
    return None


def is_unity_tests(command, cwd):
    """True for UNITY_TESTS to the letter, run in the project folder. The text is compared and
    not read: an argument, a variable, a pipe, a redirect, a second command or one blank more is
    another command, and the rules above decide on that one."""
    project = os.environ.get("CLAUDE_PROJECT_DIR")
    return command == UNITY_TESTS and bool(project) and bool(cwd) \
        and Path(cwd).resolve() == Path(project).resolve()


def main():
    try:
        data = json.load(sys.stdin)
        tool = data.get("tool_name", "")
        tool_input = data.get("tool_input") or {}
    except (ValueError, AttributeError):
        return block("guard: could not read the hook input, so the action is blocked.")

    if tool in ("Bash", "PowerShell"):
        command = str(tool_input.get("command") or "")
        if OWNER_ONLY.search(command):
            return block("BLOCKED by guard: 'lock', 'unlock' and 'report' are run only by the user. "
                         "Use 'gate.py check'.")
        if TRUSTED_FOLDER in command:
            return block("BLOCKED by guard: the user's trusted gate folder is off limits.")
        try:
            if is_unity_tests(command, data.get("cwd")):
                return 0
            why = shell_write(tool, command, data.get("cwd"), *protection(data))
        except Exception as error:  # fail closed, like every other part of the guard
            return block(f"guard: this shell command could not be read ({type(error).__name__}), "
                         "so it is blocked. Tell the user; the guard may need updating.")
        if why:
            return block(f"BLOCKED by guard: {why}. A shell command must not write a locked file, "
                         "and the guard cannot tell this one from a command that does. Do not "
                         "work around this with another command, a script or a copy. To read a "
                         "locked file use the Read or Grep tool. If the file is wrong, or the "
                         "guard is mistaken about this command, stop and report BLOCKED with "
                         "your evidence. Only the user can unlock a file or change the guard.")
        return 0

    target = tool_input.get("file_path") or tool_input.get("notebook_path")
    if not target:
        return block("guard: no file path found in the hook input, so the edit is blocked. "
                     "Tell the user; the guard may need updating.")

    cwd = data.get("cwd") or "."
    root, locked, always = protection(data)
    path = Path(target)
    if not path.is_absolute():
        path = Path(cwd) / path
    path = path.resolve()

    if TRUSTED_FOLDER in path.as_posix():
        return block("BLOCKED by guard: the user's trusted gate folder is off limits.")
    try:
        rel = path.relative_to(root).as_posix()
    except ValueError:
        return 0  # outside the project: governed by Claude Code's own permissions

    if rel.casefold() in locked or any(glob_to_regex(p).match(rel) for p in always):
        return block(f"BLOCKED by guard: {rel} is locked. Do not work around this with shell "
                     "commands, copies or config changes. If the file is wrong, stop and report "
                     "BLOCKED with your evidence. Only the user can unlock it.")
    return 0


if __name__ == "__main__":
    try:
        result = main()
    except Exception as error:  # an input the guard was not written for: fail closed
        result = block(f"guard: unexpected hook input ({type(error).__name__}), so the action "
                       "is blocked. Tell the user; the guard may need updating.")
    sys.exit(result)
