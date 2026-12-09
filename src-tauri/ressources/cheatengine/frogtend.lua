-- Frogtend : branche Cheat Engine sur le jeu lancé par Frogtend et charge sa table, sans passer par « Ouvrir un
-- processus ». Posé par Frogtend dans autorun\ ; il lit le fichier frogtend-lancement.txt (écrit par Frogtend juste
-- avant de lancer Cheat Engine), puis l'efface. Sans ce fichier, il ne fait rien.
-- Le fichier porte une date d'expiration (expire=, secondes Unix) : resté sur le disque parce que Cheat Engine n'a pas
-- démarré, il ne vaut plus pour un lancement à la main plus tard (jamais branché sur un vieux numéro de processus).
-- Un fichier sans date (écrit par un ancien Frogtend) est ignoré.
-- Fonctions de Cheat Engine (celua.txt) : getCheatEngineDir, fileExists, openProcess, loadTable, createTimer,
-- createMemoryStream (loadFromFileNoError, destroy).
local fichier = getCheatEngineDir() .. 'frogtend-lancement.txt'
if fileExists(fichier) then
  local pid, tableCT, expire, script
  for ligne in io.lines(fichier) do
    local cle, valeur = ligne:match('^(%w+)=(.*)$')
    if cle == 'pid' then
      pid = tonumber(valeur)
    elseif cle == 'expire' then
      expire = tonumber(valeur)
    elseif cle == 'table' and valeur ~= '' then
      tableCT = valeur
    elseif cle == 'script' then
      script = valeur
    end
  end
  os.remove(fichier)
  if pid and expire and os.time() <= expire then
    -- Un court délai : la fenêtre principale de Cheat Engine doit être prête.
    createTimer(800, function()
      openProcess(pid)
      if tableCT and fileExists(tableCT) then
        -- Chargement par flux (contrat 1.68, Seb 09/12). script=1 : la personne a dit oui à la question en
        -- français de Frogtend ; le 3e argument de loadTable tait alors la question anglaise de Cheat Engine et
        -- exécute le script de la table (OpenSave.pas, LoadXML(doc, merge, isTrainer)). Sans script=1, Cheat
        -- Engine garde sa propre question (le côté sûr). Fichier illisible : rien.
        local ms = createMemoryStream()
        if ms.loadFromFileNoError(tableCT) then
          loadTable(ms, false, script == '1')
        end
        ms.destroy()
      end
    end)
  end
end
