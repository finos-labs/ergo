import * as vscode from "vscode";
import { LanguageClient, type ServerOptions } from "vscode-languageclient/node";
import { documentSelector, serverCommand } from "./server.ts";
import { specStatus, startFailureText } from "./status.ts";

let client: LanguageClient | undefined;
let item: vscode.StatusBarItem | undefined;
let output: vscode.LogOutputChannel | undefined;

const start = async (context: vscode.ExtensionContext): Promise<void> => {
  const configured = vscode.workspace.getConfiguration("ergo").get<string>("path");
  const { command, args } = serverCommand(configured);
  const options: ServerOptions = { command, args };
  if (!output || !item) {
    output = vscode.window.createOutputChannel("Ergo", { log: true });
    item = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right, 0);
    context.subscriptions.push(output, item);
  }
  client = new LanguageClient("ergo", "Ergo", options, { documentSelector, outputChannel: output });
  try {
    await client.start();
  } catch (error) {
    const text = startFailureText(error, command);
    output.error(text);
    item.text = "$(error) Ergo";
    item.tooltip = text;
    item.show();
    void vscode.window.showErrorMessage(text);
    client = undefined;
    return;
  }
  const status = specStatus(client.initializeResult);
  item.text = status.text;
  item.tooltip = status.tooltip;
  item.show();
  output.info(`${status.text}. ${status.tooltip}.`);
};

export const activate = async (context: vscode.ExtensionContext): Promise<void> => {
  context.subscriptions.push(
    vscode.workspace.onDidChangeConfiguration(async (event) => {
      if (!event.affectsConfiguration("ergo.path")) return;
      await client?.stop();
      await start(context);
    }),
  );
  await start(context);
};

export const deactivate = async (): Promise<void> => {
  await client?.stop();
};
