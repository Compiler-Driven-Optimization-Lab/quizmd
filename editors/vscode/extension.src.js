// The quizmd extension: starts `quizmd lsp` for .quiz.md and .question.md
// files. Highlighting comes from syntaxes/quizmd.tmLanguage.json.
const vscode = require("vscode");
const { LanguageClient } = require("vscode-languageclient/node");

let client;

async function start() {
  const command = vscode.workspace.getConfiguration("quizmd").get("path") || "quizmd";
  client = new LanguageClient(
    "quizmd",
    "quizmd",
    { command, args: ["lsp"] },
    { documentSelector: [{ scheme: "file", language: "quizmd" }] },
  );
  try {
    await client.start();
  } catch (error) {
    client = undefined;
    vscode.window.showErrorMessage(
      `quizmd could not be started as "${command}": ${error.message}. Install quizmd, or set quizmd.path to where it is.`,
    );
  }
}

async function stop() {
  const old = client;
  client = undefined;
  if (old) await old.stop();
}

exports.activate = async function (context) {
  context.subscriptions.push(
    vscode.commands.registerCommand("quizmd.restart", async () => {
      await stop();
      await start();
    }),
    vscode.workspace.onDidChangeConfiguration(async (event) => {
      if (event.affectsConfiguration("quizmd.path")) {
        await stop();
        await start();
      }
    }),
  );
  await start();
};

exports.deactivate = stop;
