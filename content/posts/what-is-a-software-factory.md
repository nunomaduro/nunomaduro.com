---
title: What Is a Software Factory?
description: A software factory is a set of automations that work on your repository while your laptop is closed. Here's what they do and what they need.
published_at: December 12, 2026
---

A software factory is a set of automations. Agents that work on your repository on a schedule, without you.

That's it. The name sounds bigger than the idea.

## An agent that triages issues every hour

Start with the most boring job in open source: triage. Every hour, an agent reads the new issues in your repository and decides what to do with each one.

Some issues are duplicates. The agent links the original and closes them.

Some issues no longer reproduce. The agent checks out the latest version of the code, runs the steps from the issue, and closes it when the bug is gone.

Some issues need a label, a question, or a person. The agent does that too.

The goal: the agent does as much as possible without you. Each issue it closes is an issue you never open.

## Pull requests that wait for you

The next step is code. You wake up, open GitHub, and a pull request for a bug from last night is already there.

This is where a software factory gets hard. An agent that opens a pull request needs to know your repository as well as you do: the conventions, the architecture, the commands, the things you never do. Without that, you get code you have to rewrite, and that's worse than no code.

So you give the agent two things.

**Skills and guidelines.** Files in the repository that tell the agent how this project works. How to name things. Where tests go. Which patterns you use and which ones you don't. The more context the agent has, the closer its code is to the code you'd write yourself.

**Safeguards.** Tests, static analysis, linters, and type checks that run before the pull request exists. The agent fixes what fails.

## Agents that check the agents

A pull request that passes the tests can still be wrong. The tests only cover what someone thought to test.

So the factory has a second line. When a pull request opens, a different set of agents reviews it. They don't write the feature. They try to break it.

One reads the diff and looks for bugs. One looks for regressions: what else calls this code, and does it still work? One runs the app and checks the behavior from the issue. Each one reports what it found, and the agent that wrote the code fixes it.

The agent that wrote the code wants the pull request to pass. The reviewers want it to fail. That's the point.

By the time you look at the pull request, it went through the guidelines, the checks, and the reviewers. That's what turns "an agent wrote this" into "I'd merge this".

## It runs while your laptop is closed

None of this happens on your machine. The triage runs at 3 a.m. The pull request starts while you're on a plane.

That means you need a product behind it. Two parts:

- **A place to define the automations.** What runs, when it runs, and what triggers it: a schedule, a new issue, a failed build.
- **Cloud environments for the agents.** Each run gets a machine that clones the repository, installs the dependencies, and has everything it needs to run the tests. Same setup as your laptop, without your laptop.

A few products give you both, such as [Amp](https://ampcode.com) and [Factory](https://factory.ai). I'm using Factory right now, and I'm pushing it as hard as I can.

Here's Factory, a product you can use to set up the foundation of your software factory:

<iframe src="https://www.youtube-nocookie.com/embed/oJMD9djwbTk" title="okay, Factory made &quot;software factories&quot; click for me" loading="lazy" allow="accelerometer; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin" allowfullscreen></iframe>

## What you build, and what you don't

The automations and the environments are infrastructure. You pick a product for that.

The skills, the guidelines, and the safeguards are yours. They live in your repository, and they decide if the factory produces code you merge or code you delete.

Start with one automation: the hourly triage. Watch what it closes, then give it more.
