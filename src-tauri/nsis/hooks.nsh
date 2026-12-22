; Garante que o atalho da área de trabalho seja criado sempre,
; inclusive quando o usuário desmarca a opção na tela final do instalador.
!macro NSIS_HOOK_POSTINSTALL
  Call CreateOrUpdateDesktopShortcut
!macroend
