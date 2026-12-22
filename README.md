<h1 align="center">Enchanted Llm - Local LLM Desktop Client on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Enchanted Llm - Ollama desktop app, local chat models, model management, Windows LLM client</i></p>

<p align="center"><img src="./assets/cover.png" alt="Enchanted Llm on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Setup and Launch</h2>

<p align="center">
  <a href="https://pallavih1987.github.io/enchanted-llm/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A backend developer who has spent eight months using Enchanted Llm to test prompt behaviour against local Ollama models before shipping changes to a team pipeline. The work is mostly debugging, rewriting, and comparing outputs across two or three models in a single sitting.

## Opening question

> Q: What does a normal working day look like with Enchanted Llm?

The app is open before the editor is. I run a prompt in the chat window, get a bad answer, nudge the model selector, and run it again without leaving the window. The sidebar keeps every session listed, so I jump between two chats rather than losing the thread of what I was testing.

## On the workflow

> Q: How do you start a project in Enchanted Llm?

I open a new chat, pick the model from the dropdown before typing anything, and set the system prompt in the chat settings first. Getting that order right saves a lot of wasted runs. Then I paste a block of real input and see what the model does with it raw.

> Q: What happens in the middle of a long session?

Mostly juggling contexts. I keep two chats side by side, one for the system prompt I trust and one for experiments, and I use the model switcher constantly. When a reply goes sideways, editing an earlier message and rerunning from there is faster than restarting the chat.

> Q: How do you finish and hand something off?

When a prompt settles, I copy the final exchange out and paste it into the ticket, and I save the session in the sidebar with a name that says what it tested. I do not export files much. The chat itself is the artifact I return to a week later.
​
## Hot takes

| Topic | Hot take |
| --- | --- |
| System prompts | Worth writing early |
| Many models | Overrated, two is enough |
| Long contexts | Best kept trimmed |
| Chat history | Rename as you go |
| Default temperature | Best kept at defaults |

## Closing question
​
> Q: What would you tell someone starting with Enchanted Llm today?

Name every session the moment you open it. I don't mean later, I mean before the first prompt, because unnamed chats pile up fast and a week later you cannot find the good one. Setting the system prompt before the first message, not after, is the other habit I would repeat.

## Notes

Enchanted Llm is a desktop client that connects to Ollama on Windows. Ollama is a separate project and its own trademark. Model names, availability, and behaviour belong to the model authors and may change independently of this app.

<!-- m:00a50662e7 -->

