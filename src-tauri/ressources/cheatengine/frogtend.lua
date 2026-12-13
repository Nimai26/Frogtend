-- Frogtend : branche Cheat Engine sur le jeu lancé par Frogtend et charge sa table, sans passer par « Ouvrir un
-- processus ». Posé par Frogtend dans autorun\ ; il lit le fichier frogtend-lancement.txt (écrit par Frogtend juste
-- avant de lancer Cheat Engine), puis l'efface. Sans ce fichier, il ne fait rien.
-- Le fichier porte une date d'expiration (expire=, secondes Unix) : resté sur le disque parce que Cheat Engine n'a pas
-- démarré, il ne vaut plus pour un lancement à la main plus tard (jamais branché sur un vieux numéro de processus).
-- Un fichier sans date (écrit par un ancien Frogtend) est ignoré.
-- Fonctions de Cheat Engine (celua.txt) : getCheatEngineDir, fileExists, openProcess, loadTable, createTimer,
-- createMemoryStream (loadFromFileNoError, destroy), getAddressList (Count, getMemoryRecord, getMemoryRecordByID),
-- getOpenedProcessID, createPipe (acceptConnection, readByte, writeString, destroy), createThread (synchronize).
--
-- Le CANAL du menu en jeu (Frogtend 0.261.0) : seulement quand le fichier de lancement est VALIDE (daté, pas périmé),
-- avec un nom (canal=) et un secret (secret=) tirés au hasard par Frogtend pour ce branchement. Un seul client ; le
-- premier message doit être le secret, sinon le canal se ferme pour de bon. Trois commandes FERMÉES : liste,
-- activer <id> <0|1>, valeur <id> <nombre>. Le texte reçu n'est JAMAIS exécuté : il est seulement comparé à ces trois
-- formes. Chaque entrée est relue par son ID à chaque commande (aucune référence gardée) ; tout accès à la liste des
-- entrées passe par le fil principal (synchronize) ; chaque étape est protégée (pcall) : une erreur ne ferme jamais
-- Cheat Engine, elle répond « err interne ». Avant d'agir (activer, valeur), le processus ouvert par Cheat Engine doit
-- être celui du jeu (pid= du fichier), sinon « err processus » : contrôlé dans le même bloc que l'action.

local LIGNE_MAX = 128
local ENTREES_MAX = 2000
local NOMBRES = { vtByte = true, vtWord = true, vtDword = true, vtQword = true, vtSingle = true, vtDouble = true }
-- Les types ENTIERS (celua.txt, firstScan : vtByte, vtWord 2 bytes, vtDword 4 bytes, vtQword 8 bytes).
local ENTIERS = { vtByte = true, vtWord = true, vtDword = true, vtQword = true }

-- Un texte sur une ligne : sans caractère de contrôle (ni tabulation ni retour à la ligne), coupé à `max` octets.
local function nettoyer(t, max)
  local s = tostring(t or '')
  s = s:gsub('%c', ' ')
  if #s > max then
    s = s:sub(1, max)
  end
  return s
end

-- Une ligne reçue (sans le retour à la ligne), ou nil : canal coupé, ou ligne trop longue.
local function lireLigne(tube)
  local morceaux = {}
  while true do
    local o = tube.readByte()
    if o == nil then
      return nil
    end
    if o == 10 then
      return table.concat(morceaux)
    end
    if #morceaux >= LIGNE_MAX then
      return nil
    end
    morceaux[#morceaux + 1] = string.char(o)
  end
end

local function ecrire(tube, texte)
  local ok, n = pcall(function() return tube.writeString(texte .. '\n') end)
  return ok and n ~= nil
end

-- s : script d'assembleur, g : groupe sans valeur, v : valeur.
local function sorteDe(mr)
  local okT, vt = pcall(function() return mr.VarType end)
  vt = okT and tostring(vt or '') or ''
  local okS, script = pcall(function() return vt == 'vtAutoAssembler' or mr.Type == vtAutoAssembler end)
  if okS and script then
    return 's', vt
  end
  local okG, groupe = pcall(function() return mr.IsGroupHeader end)
  if okG and groupe then
    return 'g', vt
  end
  return 'v', vt
end

-- Montrée en hexadécimal (ShowAsHex) : elle se fige seulement, jamais réglée d'ici.
local function enHexa(mr)
  local ok, h = pcall(function() return mr.ShowAsHex end)
  return ok and h == true
end

local function options(mr)
  local ok, o = pcall(function() return tostring(mr.Options or '') end)
  local r = ''
  if ok then
    if o:find('moActivateChildrenAsWell', 1, true) then r = r .. 'a' end
    if o:find('moDeactivateChildrenAsWell', 1, true) then r = r .. 'd' end
    if o:find('moHideChildren', 1, true) then r = r .. 'h' end
  end
  if enHexa(mr) then r = r .. 'x' end
  return r
end

-- La valeur lue : en nombre (NumericalValue, toujours avec un point décimal) si Cheat Engine sait la lire ainsi,
-- sinon telle qu'il l'affiche. Rend aussi si elle est ILLISIBLE (Frogtend 0.261.1) : Cheat Engine 7.7 montre « ?? »
-- (Value) quand l'adresse ne se lit pas (pointeur pas résolu), et NumericalValue vaut alors nil (celua.txt : « nil if
-- it can not be parsed to a number ») ; un type numérique sans nombre lisible, ou un nombre qui n'en est pas un (nan,
-- infini), est illisible aussi. Le drapeau est dit tel quel à Frogtend (option « i »), jamais deviné par l'écran.
local function valeurDe(mr, vt)
  local hexa = enHexa(mr)
  local okN, n = pcall(function() return mr.NumericalValue end)
  if okN and type(n) == 'number' and not hexa then
    local fini = n == n and n ~= math.huge and n ~= -math.huge
    return nettoyer(tostring(n), 64), not fini
  end
  local okV, v = pcall(function() return mr.Value end)
  if not okV then return '', true end
  local t = nettoyer(v, 64)
  local nu = t:match('^%s*(.-)%s*$')
  -- Un texte : illisible seulement s'il vaut exactement « ?? ». Un nombre : « ?? » dedans, ou pas un nombre une fois
  -- la virgule française changée en point (tonumber entre parenthèses : gsub rend aussi un compte).
  local numerique = NOMBRES[vt or ''] == true and not hexa
  local illisible = nu == '??' or (numerique and (nu:find('??', 1, true) ~= nil or tonumber((nu:gsub(',', '.'))) == nil))
  return t, illisible
end

-- Dans le fil principal : la liste des entrées, relue maintenant.
local function liste(chargee)
  local ok, r = pcall(function()
    local al = getAddressList()
    local n = al.Count
    local tronque = 0
    if n > ENTREES_MAX then
      n = ENTREES_MAX
      tronque = 1
    end
    local lignes = {}
    for i = 0, n - 1 do
      local mr = al.getMemoryRecord(i)
      local okP, parent = pcall(function() return mr.Parent and mr.Parent.ID end)
      local sorte, vt = sorteDe(mr)
      local valeur, illisible = '', false
      if sorte == 'v' then
        valeur, illisible = valeurDe(mr, vt)
      end
      local okA, actif = pcall(function() return mr.Active end)
      lignes[#lignes + 1] = table.concat({
        'e', tostring(mr.ID), (okP and parent) and tostring(parent) or '', sorte, (okA and actif) and '1' or '0',
        nettoyer(vt, 32), options(mr) .. (illisible and 'i' or ''), valeur, nettoyer(mr.Description, 200)
      }, '\t')
    end
    local entete = table.concat({ 'liste', tostring(getOpenedProcessID()), chargee and '1' or '0', tostring(#lignes), tostring(tronque) }, '\t')
    if #lignes > 0 then
      return entete .. '\n' .. table.concat(lignes, '\n') .. '\nfin'
    end
    return entete .. '\nfin'
  end)
  if ok then return r end
  return 'err interne'
end

-- Dans le fil principal : active (ou coupe) l'entrée `id`, puis relit Active et AsyncProcessing avant de répondre.
local function activer(id, actif)
  local ok, r = pcall(function()
    local mr = getAddressList().getMemoryRecordByID(id)
    if mr == nil then
      return 'err inconnu'
    end
    local raison = ''
    local avant = nil
    if actif then
      pcall(function()
        avant = mr.OnActivationFailure
        mr.OnActivationFailure = function(m, pourquoi, texte)
          raison = nettoyer(pourquoi, 40)
          return false -- jamais de nouvel essai en boucle
        end
      end)
    end
    local okA = pcall(function() mr.Active = actif end)
    if actif then
      pcall(function() mr.OnActivationFailure = avant end)
    end
    if not okA and raison == '' then
      raison = 'erreur'
    end
    local okR, relu = pcall(function() return mr.Active end)
    local okC, enCours = pcall(function() return mr.AsyncProcessing end)
    return table.concat({ 'activer', tostring(id), (okR and relu) and '1' or '0', (okC and enCours) and '1' or '0', raison }, '\t')
  end)
  if ok then return r end
  return 'err interne'
end

-- Le nombre RELU juste après l'écriture vaut-il `voulu` ? Exactement pour un entier ; à la précision du type pour un
-- flottant (vtSingle : environ 7 chiffres significatifs). Relu illisible : non.
local function ecritBien(mr, vt, voulu)
  local ok, n = pcall(function() return mr.NumericalValue end)
  if not ok or type(n) ~= 'number' then
    return false
  end
  if ENTIERS[vt] then
    return n == voulu
  end
  local tolerance = math.max(1e-9, math.abs(voulu) * 1e-12)
  if vt == 'vtSingle' then
    tolerance = math.max(1e-4, math.abs(voulu) * 1e-6)
  end
  return math.abs(n - voulu) <= tolerance
end

-- La taille en bits des types entiers.
local BITS = { vtByte = 8, vtWord = 16, vtDword = 32, vtQword = 64 }

-- Montrée signée (ShowAsSigned, celua.txt : « ShowAsSigned: boolean ») : true, false, ou nil si illisible.
local function signee(mr)
  local ok, s = pcall(function() return mr.ShowAsSigned end)
  if ok and type(s) == 'boolean' then
    return s
  end
  return nil
end

-- Le nombre entier `voulu` rentre-t-il dans le type ? Signé : de -2^(b-1) à 2^(b-1)-1 ; non signé : de 0 à 2^b-1 ;
-- signe inconnu (prudent) : de -2^(b-1) à 2^b-1. Un 8 Bytes : 15 chiffres au plus rentrent toujours, sauf un négatif
-- dans un non signé.
local function dansLesBornes(vt, voulu, signe)
  local b = BITS[vt]
  if b == 64 then
    return signe ~= false or voulu >= 0
  end
  local m = 1 << b
  local bas, haut = -(m // 2), m - 1
  if signe == true then
    haut = m // 2 - 1
  elseif signe == false then
    bas = 0
  end
  return voulu >= bas and voulu <= haut
end

-- Le nombre relu diffère-t-il du voulu d'un multiple de 2^b (un nombre qui ne rentrait pas, replié par le type) ?
local function replie(mr, vt, voulu)
  local b = BITS[vt]
  if b == nil or b == 64 then
    return false
  end
  local ok, n = pcall(function() return mr.NumericalValue end)
  local relu = ok and type(n) == 'number' and math.tointeger(n) or nil
  return relu ~= nil and relu ~= voulu and (relu - voulu) % (1 << b) == 0
end

-- Dans le fil principal : règle la valeur (un NOMBRE seulement, d'après le type lu dans Cheat Engine) de l'entrée
-- `id` ; figée avant, elle est figée de nouveau à ce nombre.
-- Frogtend 0.261.2 (essai de Seb, Batman Arkham Knight, « 4 Bytes ») : écrire par `mr.NumericalValue = n` mettait 0
-- dans le jeu, sans aucune erreur (cinq fois de suite), alors que le même nombre tapé dans Cheat Engine restait.
-- celua.txt ne décrit NumericalValue que comme « The value in numerical form. nil if it can not be parsed to a
-- number » (une LECTURE), et les scripts livrés avec Cheat Engine écrivent par Value (« Value: string - The value in
-- stringform », Extensions\AITools\tools\aitools.lua : mr.Value=args.value) : c'est la voie de la saisie dans Cheat
-- Engine. Hypothèse (NON prouvée) qui irait dans le même sens : 5.0 en double vaut 0x4014000000000000 ; ses 4 octets
-- bas valent 0. Si le setter de NumericalValue écrivait un DOUBLE (8 octets) sur une entrée 4 Bytes, on relirait
-- exactement 0 (ce que Seb a vu), et les 4 octets SUIVANTS en mémoire (la case voisine du jeu) recevraient 0x40140000 :
-- un débordement silencieux. Raison de plus pour ne JAMAIS écrire par NumericalValue.
-- On écrit donc par Value, un entier SANS décimale pour un type entier, puis on RELIT :
-- - le nombre demandé : réponse « valeur … » ;
-- - un autre : l'ancienne valeur est remise PUIS RELUE ; « err bornes » si le nombre ne rentrait pas dans le type
--   (replié d'un multiple de 2^b), sinon « err ecriture » ;
-- - ni le demandé ni l'ancien : l'entrée reste LIBRE (jamais refigée à une valeur fausse) : « err ecriture_perdue ».
-- Un entier hors des bornes du type, connu AVANT : « err bornes », rien n'est écrit.
local function regler(id, nombre)
  local ok, r = pcall(function()
    local mr = getAddressList().getMemoryRecordByID(id)
    if mr == nil then
      return 'err inconnu'
    end
    local sorte, vt = sorteDe(mr)
    local n = tonumber(nombre)
    if sorte ~= 'v' or not NOMBRES[vt] or n == nil or enHexa(mr) then
      return 'err type'
    end
    -- Une valeur illisible (« ?? ») : rien n'est écrit (l'adresse ne se lit pas, elle ne s'écrit pas non plus).
    local _, illisibleAvant = valeurDe(mr, vt)
    if illisibleAvant then
      return 'err illisible'
    end
    -- Le texte écrit : un entier sans décimale pour un type entier (« 5.0 » devient « 5 ») ; le nombre tel qu'il est
    -- arrivé (point décimal) pour un flottant.
    local texte, voulu = nombre, n
    if ENTIERS[vt] then
      if math.type(n) == 'integer' then
        voulu = n
      else
        voulu = math.floor(n + 0.5)
      end
      if not dansLesBornes(vt, voulu, signee(mr)) then
        return 'err bornes'
      end
      texte = string.format('%d', voulu)
    end
    -- L'ancienne valeur, telle que Cheat Engine l'affiche (remise si l'écriture rate) et en nombre (pour la relire).
    local okV, avant = pcall(function() return mr.Value end)
    local okN, avantNombre = pcall(function() return mr.NumericalValue end)
    local okF, fige = pcall(function() return mr.Active end)
    fige = okF and fige == true
    if fige then pcall(function() mr.Active = false end) end
    pcall(function() mr.Value = texte end)
    local bien = ecritBien(mr, vt, voulu)
    if not bien and not ENTIERS[vt] then
      -- Un flottant : Cheat Engine attend peut-être la virgule (Windows réglé en français).
      pcall(function() mr.Value = (texte:gsub('%.', ',')) end)
      bien = ecritBien(mr, vt, voulu)
    end
    local horsBornes = not bien and ENTIERS[vt] and replie(mr, vt, voulu)
    -- Raté : l'ancienne valeur est remise, puis RELUE (en nombre si elle en était un, sinon son texte).
    local remise = false
    if not bien and okV and type(avant) == 'string' then
      pcall(function() mr.Value = avant end)
      if okN and type(avantNombre) == 'number' then
        remise = ecritBien(mr, vt, avantNombre)
      else
        local okR, relu = pcall(function() return mr.Value end)
        remise = okR and relu == avant
      end
    end
    -- Figée avant : refigée SEULEMENT si la valeur relue est la demandée ou l'ancienne (jamais à une valeur fausse).
    if fige and (bien or remise) then pcall(function() mr.Active = true end) end
    if not bien and not remise then
      return 'err ecriture_perdue'
    end
    if horsBornes then
      return 'err bornes'
    end
    if not bien then
      return 'err ecriture'
    end
    local okA, actif = pcall(function() return mr.Active end)
    -- Entre parenthèses : la seule valeur lue (valeurDe rend aussi le drapeau illisible, jamais mis dans la trame).
    return table.concat({ 'valeur', tostring(id), (okA and actif) and '1' or '0', (valeurDe(mr, vt)) }, '\t')
  end)
  if ok then return r end
  return 'err interne'
end

-- Un nombre de la trame `valeur`, aux mêmes bornes que Frogtend (canal_ce::nombre_sur) : « - » facultatif, 1 à 15
-- chiffres, puis au plus 6 décimales après un point (au moins une s'il y a un point).
local function nombreSur(t)
  local ent, dec = t:match('^%-?(%d+)%.(%d+)$')
  if ent == nil then
    ent = t:match('^%-?(%d+)$')
  end
  return ent ~= nil and #ent <= 15 and (dec == nil or #dec <= 6)
end

-- Dans le fil principal, d'UN seul bloc : le processus ouvert est-il toujours le jeu ? Puis l'action.
local function surLeJeu(pid, action)
  local okP, ouvert = pcall(function() return getOpenedProcessID() end)
  if not okP or ouvert ~= pid then
    return 'err processus'
  end
  return action()
end

-- Le serveur du canal, dans son propre fil (acceptConnection et readByte attendent sans bloquer Cheat Engine).
local function servir(nomCanal, secret, chargee, pid)
  createThread(function(fil)
    local tube = nil
    pcall(function()
      fil.Name = 'Frogtend'
      -- Un seul exemplaire du tube : un seul client.
      tube = createPipe(nomCanal, 4096, 262144, 1)
      if tube == nil or not tube.valid then
        return
      end
      tube.acceptConnection()
      if lireLigne(tube) ~= ('secret ' .. secret) then
        -- Secret faux : le canal se ferme pour de bon (il n'est jamais rouvert).
        ecrire(tube, 'err secret')
        return
      end
      if not ecrire(tube, 'ok canal') then
        return
      end
      while true do
        local ligne = lireLigne(tube)
        if ligne == nil then
          break
        end
        local reponse = 'err commande'
        if ligne == 'liste' then
          reponse = fil.synchronize(function() return liste(chargee) end)
        else
          local id, v = ligne:match('^activer (%d+) ([01])$')
          if id then
            reponse = fil.synchronize(function() return surLeJeu(pid, function() return activer(tonumber(id), v == '1') end) end)
          else
            local idv, nombre = ligne:match('^valeur (%d+) (%-?%d+%.?%d*)$')
            if idv and nombreSur(nombre) then
              reponse = fil.synchronize(function() return surLeJeu(pid, function() return regler(tonumber(idv), nombre) end) end)
            end
          end
        end
        if not ecrire(tube, tostring(reponse or 'err interne')) then
          break
        end
      end
    end)
    if tube ~= nil then
      pcall(function() tube.destroy() end)
    end
  end)
end

local fichier = getCheatEngineDir() .. 'frogtend-lancement.txt'
if fileExists(fichier) then
  local pid, tableCT, expire, script, canal, secret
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
    elseif cle == 'canal' then
      canal = valeur
    elseif cle == 'secret' then
      secret = valeur
    end
  end
  os.remove(fichier)
  if pid and expire and os.time() <= expire then
    -- Un court délai : la fenêtre principale de Cheat Engine doit être prête.
    createTimer(800, function()
      if not pcall(function() openProcess(pid) end) then
        return
      end
      local chargee = false
      if tableCT and fileExists(tableCT) then
        -- Chargement par flux (contrat 1.68, Seb 09/12). script=1 : la personne a dit oui à la question en
        -- français de Frogtend ; le 3e argument de loadTable tait alors la question anglaise de Cheat Engine et
        -- exécute le script de la table (OpenSave.pas, LoadXML(doc, merge, isTrainer)). Sans script=1, Cheat
        -- Engine garde sa propre question (le côté sûr). Fichier illisible : rien.
        local ms = createMemoryStream()
        if ms.loadFromFileNoError(tableCT) then
          local ok = pcall(function() loadTable(ms, false, script == '1') end)
          chargee = ok and getAddressList().Count > 0
        end
        ms.destroy()
      end
      -- Le canal : seulement avec un nom et un secret de la forme de ceux de Frogtend.
      if canal and secret and #canal <= 64 and canal:match('^frogtend%-ce%-%x+$') and #secret >= 32 and #secret <= 128 and secret:match('^%x+$') then
        servir(canal, secret, chargee, pid)
      end
    end)
  end
end
