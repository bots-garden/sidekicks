// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Every text of the interface, in English and in French, side by side (ADR 0011).
//!
//! The table is one macro call: a key cannot exist without both texts, so a missing translation
//! does not compile. A test checks that both texts of a key use the same `{variables}`. Adding
//! the texts of a feature is part of that feature.

macro_rules! texts {
    ($( $(#[$doc:meta])* $key:ident => ($en:literal, $fr:literal), )*) => {
        /// A text of the interface. [`Text::render`] gives it in a language.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Text {
            $( $(#[$doc])* $key, )*
        }

        impl Text {
            /// Every text, in the order of the table.
            pub const ALL: &'static [Text] = &[$(Text::$key,)*];

            /// The text in `language`, its `{variables}` not yet filled in.
            #[must_use]
            pub const fn template(self, language: super::Language) -> &'static str {
                match (self, language) {
                    $(
                        (Text::$key, super::Language::English) => $en,
                        (Text::$key, super::Language::French) => $fr,
                    )*
                }
            }
        }
    };
}

texts! {
    /// The dock's Channels panel.
    PanelChannels => ("Channels", "Canaux"),
    /// The dock's Agents panel.
    PanelAgents => ("Agents", "Agents"),
    /// The dock's Settings panel.
    PanelSettings => ("Settings", "Réglages"),
    /// The dock's Logs panel.
    PanelLogs => ("Logs", "Journaux"),
    /// What the Channels panel will hold.
    ChannelsPlaceholder => ("The channels of this configuration will be listed here.", "Les canaux de cette configuration seront listés ici."),
    /// What the Settings panel will hold.
    SettingsPlaceholder => ("The configuration file will be edited here.", "Le fichier de configuration sera modifié ici."),
    /// The button that folds or unfolds the dock (its accessible name).
    FoldDock => ("Fold or unfold the dock", "Replier ou déplier le dock"),
    /// The list of the dock's buttons (its accessible name).
    DockPanels => ("Panels", "Panneaux"),
    /// The resizable group of the dock and the centre (its accessible name).
    DockAndCentre => ("Dock and centre", "Dock et centre"),
    /// The dock panel of the resizable group (its accessible name).
    Dock => ("Dock", "Dock"),
    /// The centre of the resizable group (its accessible name).
    Centre => ("Centre", "Centre"),
    /// The divider between the dock and the centre (its accessible name).
    ResizeDock => ("Resize the dock", "Redimensionner le dock"),
    /// The first line of the welcome text.
    Welcome => ("Welcome to Sidekicks.", "Bienvenue dans Sidekicks."),
    /// The second line of the welcome text.
    WelcomeNext => ("Channels, agents and settings arrive with the next versions.", "Les canaux, les agents et les réglages arrivent avec les prochaines versions."),
    /// The status line: the configuration file in use.
    StatusConfig => ("Configuration: {file}", "Configuration : {file}"),
    /// The list of the messages of a conversation (its accessible name).
    ConversationMessages => ("Messages", "Messages"),
    /// A conversation with no message yet.
    ConversationEmpty => ("Write your first message to {agent}.", "Écrivez votre premier message à {agent}."),
    /// The author of the person's own messages.
    MessageYou => ("You", "Vous"),
    /// A message of the person waiting for the answer being written to end.
    MessageQueued => ("waiting", "en attente"),
    /// An answer that has no words yet, or whose agent reasons.
    MessageThinking => ("thinking…", "réfléchit…"),
    /// An answer being written.
    MessageTyping => ("writing…", "écrit…"),
    /// An answer whose agent runs a tool.
    MessageUsingTool => ("using a tool…", "utilise un outil…"),
    /// The folded reasoning of an agent.
    MessageThought => ("Reasoning", "Réflexion"),
    /// An answer the person stopped.
    StopCancelled => ("Answer stopped.", "Réponse arrêtée."),
    /// An answer cut by the model's length limit.
    StopMaxTokens => ("Answer cut: the agent reached its length limit.", "Réponse coupée : l'agent a atteint sa limite de longueur."),
    /// An answer cut by the agent's limit of steps.
    StopMaxTurnRequests => ("Answer cut: the agent reached its maximum number of steps.", "Réponse coupée : l'agent a atteint son nombre maximal d'étapes."),
    /// An answer the agent refused to give.
    StopRefusal => ("The agent refused to answer.", "L'agent a refusé de répondre."),
    /// An answer that ended with an error, followed by the agent's explanation.
    MessageError => ("The answer ended with an error.", "La réponse s'est terminée sur une erreur."),
    /// A message of the person that Stop dropped from the queue.
    MessageNotSent => ("Message not sent (answer stopped).", "Message non envoyé (réponse arrêtée)."),
    /// A tool call not started yet.
    ToolPending => ("waiting", "en attente"),
    /// A tool call running.
    ToolRunning => ("running", "en cours"),
    /// A tool call that succeeded.
    ToolDone => ("done", "terminé"),
    /// A tool call that failed.
    ToolFailed => ("failed", "échoué"),
    /// The header of a tool call card (its accessible name): its kind, its title, its status.
    ToolCardLabel => ("{kind}: {title} — {status}", "{kind} : {title} — {status}"),
    /// A tool call that reads files or data.
    ToolKindRead => ("Read", "Lecture"),
    /// A tool call that changes files.
    ToolKindEdit => ("Edit", "Modification"),
    /// A tool call that removes files or data.
    ToolKindDelete => ("Delete", "Suppression"),
    /// A tool call that moves or renames files.
    ToolKindMove => ("Move", "Déplacement"),
    /// A tool call that searches.
    ToolKindSearch => ("Search", "Recherche"),
    /// A tool call that runs a command.
    ToolKindExecute => ("Command", "Commande"),
    /// A tool call the agent uses to reason or plan.
    ToolKindThink => ("Reasoning", "Réflexion"),
    /// A tool call that fetches something from the network.
    ToolKindFetch => ("Web", "Web"),
    /// A tool call that switches the session's mode.
    ToolKindSwitchMode => ("Mode", "Mode"),
    /// Any other tool call.
    ToolKindOther => ("Tool", "Outil"),
    /// The title of what a tool was given, in its card.
    ToolInput => ("Input", "Entrée"),
    /// The title of what a tool gave back, in its card.
    ToolOutput => ("Output", "Sortie"),
    /// The title of a change to an existing file, in a tool call card.
    ToolChange => ("Change — {path}", "Modification — {path}"),
    /// The title of a file a tool creates, in a tool call card.
    ToolNewFile => ("New file — {path}", "Nouveau fichier — {path}"),
    /// Unchanged lines of a file left out of a diff.
    ToolSkippedLines => ("⋯ {count} unchanged lines", "⋯ {count} lignes inchangées"),
    /// The end of an output or a diff too long to be shown whole.
    ToolCut => ("… {count} more lines not shown", "… {count} lignes de plus non affichées"),
    /// A permission card (its accessible name): what the agent asks.
    PermissionCardLabel => ("Permission request: {request}", "Demande de permission : {request}"),
    /// What an agent asks: to read a file.
    PermissionAsksRead => ("{agent} wants to read a file", "{agent} veut lire un fichier"),
    /// What an agent asks: to change a file.
    PermissionAsksEdit => ("{agent} wants to change a file", "{agent} veut modifier un fichier"),
    /// What an agent asks: to delete a file.
    PermissionAsksDelete => ("{agent} wants to delete a file", "{agent} veut supprimer un fichier"),
    /// What an agent asks: to move or rename a file.
    PermissionAsksMove => ("{agent} wants to move or rename a file", "{agent} veut déplacer ou renommer un fichier"),
    /// What an agent asks: to search the files.
    PermissionAsksSearch => ("{agent} wants to search the files", "{agent} veut chercher dans les fichiers"),
    /// What an agent asks: to run a command.
    PermissionAsksExecute => ("{agent} wants to run a command", "{agent} veut exécuter une commande"),
    /// What an agent asks: to use a tool to reason.
    PermissionAsksThink => ("{agent} wants to think with a tool", "{agent} veut réfléchir avec un outil"),
    /// What an agent asks: to open a page on the internet.
    PermissionAsksFetch => ("{agent} wants to open a page on the internet", "{agent} veut consulter une page sur internet"),
    /// What an agent asks: to change how it works in this conversation.
    PermissionAsksSwitchMode => ("{agent} wants to change how it works", "{agent} veut changer sa façon de travailler"),
    /// What an agent asks: anything else.
    PermissionAsksOther => ("{agent} wants to use a tool", "{agent} veut utiliser un outil"),
    /// A permission whose action may destroy data.
    PermissionIrreversible => ("⚠ This may not be undoable: check before allowing.", "⚠ Action peut-être irréversible : vérifiez avant d'autoriser."),
    /// A permission asked again after refusals.
    PermissionInsists => ("{agent} insists after {count} refusals. You can stop it.", "{agent} insiste après {count} refus. Vous pouvez l'arrêter."),
    /// The folded technical details of a permission request.
    PermissionDetails => ("Technical details", "Détails techniques"),
    /// The button that allows this call only.
    PermissionAllowOnce => ("Allow once", "Autoriser une fois"),
    /// The button that allows this kind of call for the rest of the session.
    PermissionAllowAlways => ("Always allow in this session", "Toujours autoriser dans cette session"),
    /// The button that refuses this kind of call for the rest of the session: the main refusal.
    PermissionRejectAlways => ("Refuse for this session", "Refuser pour cette session"),
    /// The button that refuses this call only.
    PermissionRejectOnce => ("Refuse just this once", "Refuser juste cette fois"),
    /// The accessible description of an answer: the agent's own words for it.
    PermissionAgentWords => ("The agent calls it “{name}”", "L'agent l'appelle « {name} »"),
    /// The Stop button of a permission card (its accessible name).
    PermissionStop => ("Stop the answer of {agent}", "Arrêter la réponse de {agent}"),
    /// A permission answered: allowed once.
    PermissionAllowedOnce => ("Allowed once.", "Autorisé une fois."),
    /// A permission answered: allowed for the session.
    PermissionAllowedAlways => ("Allowed for this session.", "Autorisé pour cette session."),
    /// A permission answered: refused this time.
    PermissionRefusedOnce => ("Refused this time.", "Refusé cette fois."),
    /// A permission answered: refused for the session.
    PermissionRefusedAlways => ("Refused for this session.", "Refusé pour cette session."),
    /// A permission nobody answered: the answer was stopped.
    PermissionCancelled => ("Not answered: the answer was stopped.", "Sans réponse : la réponse a été arrêtée."),
    /// The turn line: an agent writes its answer.
    TurnAnswering => ("{agent} is answering…", "{agent} répond…"),
    /// The turn line: messages of the person waiting for the turn to end.
    TurnWaiting => ("{count} waiting", "{count} en attente"),
    /// The context usage gauge: the share of the agent's context window in use, and the tokens.
    Usage => ("context: {percent} % ({used} / {size})", "contexte : {percent} % ({used} / {size})"),
    /// The context usage gauge (its accessible name).
    UsageLabel => ("Context of {agent}", "Contexte de {agent}"),
    /// What the context usage gauge measures (its accessible description).
    UsageHint => ("Share of the agent's conversation memory already used", "Part de la mémoire de conversation de l'agent déjà utilisée"),
    /// The banner of an agent whose last tool calls all failed.
    Stuck => ("{agent} is going in circles: {count} tools failed in a row.", "{agent} tourne en rond : {count} outils ont échoué d'affilée."),
    /// The button of that banner.
    StopAgent => ("■ Stop {agent}", "■ Arrêter {agent}"),
    /// The message box (its accessible name).
    ComposerLabel => ("Your message", "Votre message"),
    /// What the empty message box says.
    ComposerPlaceholder => ("Write to {agent}…", "Écrivez à {agent}…"),
    /// The keys of the message box.
    ComposerHint => ("Enter to send · Shift+Enter for a new line · ↑ previous messages", "Entrée pour envoyer · Maj+Entrée pour une nouvelle ligne · ↑ messages précédents"),
    /// The button that sends the message.
    ComposerSend => ("Send", "Envoyer"),
    /// The button that stops the answer being written.
    ComposerStop => ("■ Stop", "■ Arrêter"),
    /// The Settings editor (its accessible name).
    SettingsEditor => ("Configuration file", "Fichier de configuration"),
    /// The Settings button that writes the file.
    SettingsSave => ("Save", "Enregistrer"),
    /// The Settings button that puts the file's text back in the editor.
    SettingsRevert => ("Revert", "Revenir au fichier"),
    /// Said once the file is written.
    SettingsSaved => ("Saved.", "Enregistré."),
    /// The list of the problems of the text (its accessible name).
    SettingsProblems => ("Problems of the configuration", "Problèmes de la configuration"),
    /// Shown when the text has no problem.
    SettingsValid => ("No problem: the configuration is valid.", "Aucun problème : la configuration est valide."),
    /// The field where the path of another configuration is typed.
    SettingsOpenPath => ("Path of a configuration file", "Chemin d'un fichier de configuration"),
    /// The Settings button that opens the file typed.
    SettingsOpen => ("Open…", "Ouvrir…"),
    /// A recent file's button (its accessible name).
    SettingsOpenRecent => ("Open {file}", "Ouvrir {file}"),
    /// The title of the recent files.
    SettingsRecent => ("Recent files", "Fichiers récents"),
    /// The status line: one agent running.
    StatusAgentsOne => ("● {count} active agent", "● {count} agent actif"),
    /// The status line: no agent or several agents running.
    StatusAgentsOther => ("● {count} active agents", "● {count} agents actifs"),
    /// The status line: agents in the error state.
    StatusAgentsInError => ("{count} in error", "{count} en erreur"),
    /// Said where agents are listed when there is none.
    AgentsEmpty => ("No agent yet.", "Aucun agent pour le moment."),
    /// The row of buttons that chooses whose log is shown (its accessible name).
    LogsOf => ("Log of", "Journal de"),
    /// The lines of the log shown (its accessible name).
    LogLines => ("Log lines", "Lignes du journal"),
    /// The button that folds the list of agents: how many there are.
    AgentsCount => ("Agents ({count})", "Agents ({count})"),
    /// The button that folds or unfolds the list of agents (its accessible name).
    AgentsFold => ("Fold or unfold the list of agents", "Replier ou déplier la liste des agents"),
    /// The list of agents (its accessible name).
    AgentsList => ("Agents of this configuration", "Agents de cette configuration"),
    /// An agent's avatar and title: the button that opens its direct conversation.
    AgentOpen => ("Open the conversation with {agent}", "Ouvrir la conversation avec {agent}"),
    /// The button that opens an agent's view: its folder and its terminals.
    AgentFolder => ("Open the folder of {agent}", "Ouvrir le dossier de {agent}"),
    /// The button that starts an agent.
    AgentStart => ("Start {agent}", "Démarrer {agent}"),
    /// The button that restarts an agent.
    AgentRestart => ("Restart {agent}", "Redémarrer {agent}"),
    /// The button that stops an agent.
    AgentStop => ("Stop {agent}", "Arrêter {agent}"),
    /// The state `stopped`.
    StateStopped => ("stopped", "arrêté"),
    /// The state `starting`, or its last step (`connecting`).
    StateStarting => ("starting…", "démarre…"),
    /// The state `ready`.
    StateReady => ("ready", "prêt"),
    /// The state `busy`.
    StateBusy => ("busy", "occupé"),
    /// The state `error`.
    StateError => ("error", "erreur"),
    /// After the state of a running agent whose definition changed in the configuration.
    AgentRestartToApply => ("restart to apply changes", "à redémarrer pour appliquer les changements"),
    /// A start at its step `checking`: the sandbox is looked at.
    StepChecking => ("getting ready…", "se prépare…"),
    /// A start at its step `preparing`: the sandbox is created or started.
    StepPreparing => ("creating its sandbox…", "crée sa sandbox…"),
    /// Said in the Logs panel while the log shown is empty.
    LogsEmpty => ("Nothing yet: the log fills up when the agent starts.", "Rien pour l'instant : le journal se remplit quand l'agent démarre."),
    /// An error explained (its accessible name): its message.
    ErrorLabel => ("Error: {message}", "Erreur : {message}"),
    /// The folded technical text of an error explained.
    ErrorDetails => ("Technical details", "Détails techniques"),
    /// Error: sbx needs the person signed in to Docker.
    ErrorSbxNotSignedIn => ("Docker Sandboxes (sbx) needs you to be signed in to Docker.", "Docker Sandboxes (sbx) a besoin que vous soyez connecté à Docker."),
    /// What to do: sign in to Docker.
    ErrorSbxNotSignedInAction => ("In a terminal, run sbx login (a free Docker account is enough), then start the agent again.", "Dans un terminal, lancez sbx login (un compte Docker gratuit suffit), puis redémarrez l'agent."),
    /// Error: sbx cannot be started.
    ErrorSbxMissing => ("Sidekicks cannot run Docker Sandboxes (sbx): it is not installed, or not where Sidekicks looks for it.", "Sidekicks ne peut pas lancer Docker Sandboxes (sbx) : il n'est pas installé, ou pas là où Sidekicks le cherche."),
    /// What to do: install sbx.
    ErrorSbxMissingAction => ("Install Docker Sandboxes, check that sbx works in a terminal, then start the agent again.", "Installez Docker Sandboxes, vérifiez que sbx fonctionne dans un terminal, puis redémarrez l'agent."),
    /// Error: the agent's sandbox does not exist.
    ErrorSandboxMissing => ("The sbx sandbox {sandbox} does not exist.", "La sandbox sbx {sandbox} n'existe pas."),
    /// What to do: create the sandbox.
    ErrorSandboxMissingAction => ("Create it with sbx env create in the agent's folder, or correct the agent's command in Settings.", "Créez-la avec sbx env create dans le dossier de l'agent, ou corrigez la commande de l'agent dans les Réglages."),
    /// Error: a runtime Sidekicks does not run.
    ErrorUnsupportedRuntime => ("This agent uses the runtime {runtime}, which Sidekicks does not run: only agents in Docker sandboxes are supported.", "Cet agent utilise le runtime {runtime}, que Sidekicks ne lance pas : seuls les agents dans des sandboxes Docker sont pris en charge."),
    /// What to do: move the agent to an sbx sandbox.
    ErrorUnsupportedRuntimeAction => ("Describe the agent with an sbxenv.yaml and set runtime: type: sbx in Settings. Its entry is kept as written meanwhile.", "Décrivez l'agent avec un sbxenv.yaml et mettez runtime: type: sbx dans les Réglages. Son entrée est gardée telle quelle en attendant."),
    /// Error: the agent's program cannot be found.
    ErrorProgramNotFound => ("The program {program} cannot be found.", "Le programme {program} est introuvable."),
    /// What to do: install the program or give its path.
    ErrorProgramNotFoundAction => ("Install it, or write its full path in the agent's command in Settings, then start the agent again.", "Installez-le, ou écrivez son chemin complet dans la commande de l'agent dans les Réglages, puis redémarrez l'agent."),
    /// Error: the agent's program is not executable.
    ErrorProgramNotExecutable => ("The program {program} cannot be run: it is not executable.", "Le programme {program} ne peut pas être lancé : il n'est pas exécutable."),
    /// What to do: make the program executable.
    ErrorProgramNotExecutableAction => ("In a terminal, run chmod +x on it, then start the agent again.", "Dans un terminal, lancez chmod +x dessus, puis redémarrez l'agent."),
    /// Error: the agent's program could not be started.
    ErrorStartFailed => ("Sidekicks could not start the program {program}.", "Sidekicks n'a pas pu démarrer le programme {program}."),
    /// What to do: check the program.
    ErrorStartFailedAction => ("Check that it is installed and starts in a terminal, then start the agent again; the technical details say more.", "Vérifiez qu'il est installé et qu'il démarre dans un terminal, puis redémarrez l'agent ; les détails techniques en disent plus."),
    /// Error: the agent did not finish its start in time.
    ErrorNoAnswer => ("The agent did not answer within {seconds} seconds of its start.", "L'agent n'a pas répondu dans les {seconds} secondes après son démarrage."),
    /// What to do: check the sandbox and that the program speaks ACP.
    ErrorNoAnswerAction => ("Check that its sandbox exists and that its program speaks ACP (its log, in the Logs panel, tells more), then start it again.", "Vérifiez que sa sandbox existe et que son programme parle ACP (son journal, dans le panneau Journaux, en dit plus), puis redémarrez-le."),
    /// Error: the agent speaks another version of ACP.
    ErrorProtocolRefused => ("This agent speaks a version of the Agent Client Protocol that Sidekicks does not know.", "Cet agent parle une version de l'Agent Client Protocol que Sidekicks ne connaît pas."),
    /// What to do: update the agent or Sidekicks.
    ErrorProtocolRefusedAction => ("Update the agent or Sidekicks, and check that the agent's command starts it in ACP mode.", "Mettez à jour l'agent ou Sidekicks, et vérifiez que la commande de l'agent le démarre en mode ACP."),
    /// Error: the agent is not signed in to its service.
    ErrorAuthRequired => ("The agent is not signed in: it has no API key, and nobody signed in with an account yet.", "L'agent n'est pas connecté : il n'a pas de clé d'API, et personne ne s'est encore connecté avec un compte."),
    /// What to do: sign the agent in.
    ErrorAuthRequiredAction => ("Give it its key as a secret of its sandbox (sbx secret set), or sign in in its sandbox, then start it again.", "Donnez-lui sa clé comme secret de sa sandbox (sbx secret set), ou connectez-vous dans sa sandbox, puis redémarrez-le."),
    /// Error: the agent cannot reach a service.
    ErrorUnreachable => ("The agent cannot reach a service it needs, such as its model server.", "L'agent n'arrive pas à joindre un service dont il a besoin, comme son serveur de modèles."),
    /// What to do: check the service and the network policy.
    ErrorUnreachableAction => ("Check that the service runs; from a sandbox, sbx policy log shows whether its network policy blocks it. Then try again.", "Vérifiez que le service tourne ; depuis une sandbox, sbx policy log montre si sa politique réseau le bloque. Puis réessayez."),
    /// Error: the agent's process stopped on its own.
    ErrorAgentStopped => ("The agent stopped unexpectedly.", "L'agent s'est arrêté de façon inattendue."),
    /// What to do: read its log and start it again.
    ErrorAgentStoppedAction => ("Its log, in the Logs panel, tells why. Start it again from the Agents panel.", "Son journal, dans le panneau Journaux, en donne la raison. Redémarrez-le depuis le panneau Agents."),
    /// Error: the agent answered with an error.
    ErrorAgentReported => ("The agent could not do what was asked.", "L'agent n'a pas pu faire ce qui était demandé."),
    /// What to do: try again.
    ErrorAgentReportedAction => ("Try again, perhaps in other words; the technical details give the agent's own message.", "Réessayez, peut-être en d'autres mots ; les détails techniques donnent le message de l'agent."),
    /// Error: the agent was stopped while it was starting.
    ErrorStoppedWhileStarting => ("The agent was stopped while it was starting.", "L'agent a été arrêté pendant son démarrage."),
    /// What to do: start it again.
    ErrorStoppedWhileStartingAction => ("Start it again if you still need it.", "Redémarrez-le si vous en avez encore besoin."),
    /// Error: no agent has this name.
    ErrorUnknownAgent => ("The agent {agent} is not in the configuration.", "L'agent {agent} n'est pas dans la configuration."),
    /// What to do: add it back or talk to another agent.
    ErrorUnknownAgentAction => ("Add it back in Settings, or talk to another agent.", "Ajoutez-le de nouveau dans les Réglages, ou parlez à un autre agent."),
    /// Error: the limit of running agents is reached.
    ErrorLimitReached => ("Already {limit} agents are working, the most allowed at once.", "Déjà {limit} agents travaillent, le maximum autorisé en même temps."),
    /// What to do: wait, stop one, or raise the limit.
    ErrorLimitReachedAction => ("Wait for one to finish, stop one in the Agents panel, or raise limits.maxRunningAgents in Settings.", "Attendez qu'un agent ait fini, arrêtez-en un dans le panneau Agents, ou augmentez limits.maxRunningAgents dans les Réglages."),
    /// Error: Sidekicks is quitting.
    ErrorShuttingDown => ("Sidekicks is quitting: no agent is started any more.", "Sidekicks se ferme : plus aucun agent n'est démarré."),
    /// What to do: open Sidekicks again.
    ErrorShuttingDownAction => ("Open Sidekicks again to go on.", "Rouvrez Sidekicks pour continuer."),
    /// Error: the configuration has mistakes.
    ErrorConfigInvalid => ("The configuration has mistakes: Sidekicks did not write it.", "La configuration contient des erreurs : Sidekicks ne l'a pas écrite."),
    /// What to do: fix the problems listed.
    ErrorConfigInvalidAction => ("Fix the problems listed, each says what to change on its line, then try again.", "Corrigez les problèmes listés, chacun dit quoi changer sur sa ligne, puis réessayez."),
    /// Error: the configuration file cannot be read.
    ErrorConfigUnreadable => ("Sidekicks cannot read the configuration file {file}.", "Sidekicks ne peut pas lire le fichier de configuration {file}."),
    /// What to do: check the file.
    ErrorConfigUnreadableAction => ("Check that the file exists and that you may read it, or open another configuration.", "Vérifiez que le fichier existe et que vous pouvez le lire, ou ouvrez une autre configuration."),
    /// Error: the configuration file cannot be written.
    ErrorConfigUnwritable => ("Sidekicks cannot write the configuration file {file}.", "Sidekicks ne peut pas écrire le fichier de configuration {file}."),
    /// What to do: check the folder and the rights.
    ErrorConfigUnwritableAction => ("Check that its folder exists and that you may write in it (the file may be read-only), then save again.", "Vérifiez que son dossier existe et que vous pouvez y écrire (le fichier est peut-être en lecture seule), puis enregistrez de nouveau."),
}
