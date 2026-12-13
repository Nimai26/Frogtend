-- Harnais de `regler` (frogtend.lua), rejoué par le test Rust ignoré `le_harnais_lua_rejoue_regler_avec_le_lua_de_cheat_engine`
-- (cheatengine.rs) avec le Lua 5.3 livré avec Cheat Engine (lua53-64.dll ; Cheat Engine n'est PAS lancé). Ce texte est
-- ajouté APRÈS les fonctions du script (coupé avant la lecture du fichier de lancement) : il voit ses `local`.
-- Une fausse entrée de Cheat Engine : la mémoire du jeu est `etat.mem`. NumericalValue en écriture reproduit le défaut
-- vu chez Seb (0 écrit, sans erreur) ; Value en écriture lit le texte comme la saisie de Cheat Engine.
-- Modes : nil (normal), 'fr' (virgule décimale), 'sourd' (toute écriture met 0), 'refus' (toute écriture est ignorée),
-- 'sansNombre' (NumericalValue illisible, Value lisible).
local ecritParNumerical = false
local function entree(vt, mem, mode, signe)
  local etat = { mem = mem, actif = false, vt = vt }
  local entier = (vt == 'vtByte' or vt == 'vtWord' or vt == 'vtDword' or vt == 'vtQword')
  local mt = {}
  mt.__index = function(_, k)
    if k == 'VarType' then return etat.vt end
    if k == 'Type' then return 0 end
    if k == 'IsGroupHeader' then return false end
    if k == 'ShowAsHex' then return false end
    if k == 'ShowAsSigned' then
      if signe == 'illisible' then error('pas de ShowAsSigned') end
      return signe
    end
    if k == 'Active' then return etat.actif end
    if k == 'NumericalValue' then
      if mode == 'sansNombre' then return nil end
      return etat.mem
    end
    if k == 'Value' then
      if etat.mem == nil then return '??' end
      local t = tostring(etat.mem)
      if mode == 'fr' then t = t:gsub('%.', ',') end
      return t
    end
    return nil
  end
  mt.__newindex = function(_, k, v)
    if k == 'Active' then etat.actif = v; return end
    if k == 'NumericalValue' then ecritParNumerical = true; etat.mem = 0; return end
    if k == 'Value' then
      if mode == 'sourd' then etat.mem = 0; return end
      if mode == 'refus' then return end
      local s = tostring(v)
      if entier then
        local i = math.tointeger(tonumber(s))
        if i == nil then error('pas un entier : ' .. s) end
        if vt == 'vtDword' and i < 0 then i = i + 4294967296 end -- non signé : replié
        etat.mem = i
      else
        if mode == 'fr' then
          if s:find('.', 1, true) then error('virgule attendue') end
          s = s:gsub(',', '.')
        end
        local x = tonumber(s)
        if x == nil then error('pas un nombre') end
        if vt == 'vtSingle' then x = string.unpack('f', string.pack('f', x)) end
        etat.mem = x
      end
      return
    end
    error('propriété inconnue ' .. k)
  end
  return setmetatable({}, mt), etat
end

local courant
getAddressList = function()
  return { getMemoryRecordByID = function(id) if id == 1 then return courant end return nil end }
end

local cas = 0
local function egal(a, b, quoi)
  cas = cas + 1
  if a ~= b then error(quoi .. ' : attendu « ' .. tostring(b) .. ' », obtenu « ' .. tostring(a) .. ' »', 2) end
end

local e, s
-- Le cas de Seb : 4 Bytes à 4, ▶ envoie « 5 ».
e, s = entree('vtDword', 4); courant = e
egal(regler(1, '5'), 'valeur\t1\t0\t5', 'réponse 4 Bytes'); egal(s.mem, 5, 'mémoire 4 Bytes')
egal(ecritParNumerical, false, 'NumericalValue jamais écrit')
-- « 5.0 » sur un entier : écrit 5, un entier.
e, s = entree('vtDword', 4); courant = e
egal(regler(1, '5.0'), 'valeur\t1\t0\t5', 'réponse 5.0'); egal(math.type(s.mem), 'integer', 'entier écrit')
-- Un grand 8 Bytes (15 chiffres) : exact, sans passer par un flottant.
e, s = entree('vtQword', 1); courant = e
egal(regler(1, '123456789012345'), 'valeur\t1\t0\t123456789012345', 'grand 8 Bytes')
-- Figée : refigée au nouveau nombre.
e, s = entree('vtWord', 9); s.actif = true; courant = e
egal(regler(1, '10'), 'valeur\t1\t1\t10', 'réponse figée'); egal(s.actif, true, 'refigée')
-- Écriture ignorée par Cheat Engine : l'ancienne valeur (intacte) est relue, refigée, « err ecriture ».
e, s = entree('vtDword', 4, 'refus'); s.actif = true; courant = e
egal(regler(1, '5'), 'err ecriture', 'écriture ignorée'); egal(s.mem, 4, 'ancienne intacte'); egal(s.actif, true, 'refigée (ancienne relue)')
-- Écriture fausse ET remise fausse (tout devient 0) : laissée LIBRE, « err ecriture_perdue ».
e, s = entree('vtDword', 4, 'sourd'); s.actif = true; courant = e
egal(regler(1, '5'), 'err ecriture_perdue', 'ni écrite ni remise'); egal(s.actif, false, 'jamais refigée à une valeur fausse')
-- Remise relue par son TEXTE quand NumericalValue ne se lit pas.
local e2, s2 = entree('vtDword', 4, 'sansNombre'); courant = e2
egal(regler(1, '5'), 'err ecriture', 'relu illisible, remise relue par le texte'); egal(s2.mem, 4, 'ancienne remise (texte)')
-- Bornes connues AVANT : rien n'est écrit, rien n'est défigé.
e, s = entree('vtDword', 0, nil, false); s.actif = true; courant = e
egal(regler(1, '-1'), 'err bornes', 'négatif dans un non signé'); egal(s.mem, 0, 'rien écrit'); egal(s.actif, true, 'toujours figée')
e, s = entree('vtByte', 7, nil, true); courant = e
egal(regler(1, '128'), 'err bornes', '128 dans un octet signé')
egal(regler(1, '-128'), 'valeur\t1\t0\t-128', '-128 dans un octet signé')
e, s = entree('vtByte', 7); courant = e
egal(regler(1, '300'), 'err bornes', '300 dans un octet (signe inconnu)')
e, s = entree('vtWord', 7, nil, false); courant = e
egal(regler(1, '65535'), 'valeur\t1\t0\t65535', '65535 dans 2 Bytes non signé')
e, s = entree('vtQword', 7, nil, false); courant = e
egal(regler(1, '-1'), 'err bornes', 'négatif dans un 8 Bytes non signé')
-- Bornes vues APRÈS (signe illisible, prudent) : replié de 2^32, ancienne valeur remise, « err bornes ».
e, s = entree('vtDword', 4, nil, 'illisible'); courant = e
egal(regler(1, '-1'), 'err bornes', 'replié de 2^32'); egal(s.mem, 4, 'ancienne remise après repli')
-- Flottants : au point ; à la virgule ; précision de vtSingle.
e, s = entree('vtSingle', 1.5); courant = e
egal(regler(1, '2.5'), 'valeur\t1\t0\t2.5', 'float point'); egal(s.mem, 2.5, 'mémoire float')
e, s = entree('vtDouble', 1.5, 'fr'); courant = e
local r = regler(1, '2.25'); egal(s.mem, 2.25, 'mémoire double fr'); egal(r:sub(1, 8), 'valeur\t1', 'réponse double fr')
e, s = entree('vtSingle', 0); courant = e
egal(regler(1, '0.1'):sub(1, 8), 'valeur\t1', 'float 0.1')
-- Illisible, inconnue, texte.
e, s = entree('vtDword', nil); courant = e
egal(regler(1, '5'), 'err illisible', 'illisible')
courant = nil
egal(regler(1, '5'), 'err inconnu', 'inconnue')
e, s = entree('vtString', 4); courant = e
egal(regler(1, '5'), 'err type', 'texte')
-- La trame : les bornes de canal_ce::nombre_sur.
egal(nombreSur('5'), true, 'nombre 5'); egal(nombreSur('-12.5'), true, 'nombre -12.5')
egal(nombreSur('123456789012345'), true, '15 chiffres'); egal(nombreSur('1234567890123456'), false, '16 chiffres')
egal(nombreSur('1.123456'), true, '6 décimales'); egal(nombreSur('1.1234567'), false, '7 décimales')
egal(nombreSur('5.'), false, 'point sans décimale'); egal(nombreSur('--5'), false, 'deux signes')
print('harnais : ' .. cas .. ' vérifications passées')
