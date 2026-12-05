//! M5a (04/12) : le VRAI PC pour les trainers (contrat 1.63 lot 4a) — le SEUL module de Frogtend (avec l'installeur hors
//! ligne de GOG) qui demande l'élévation à Windows (« runas »). Rien ici n'est appelé par un test : les tests passent par
//! le faux PC de `trainers.rs`.
//!
//! - lancement normal : `std::process::Command` (jamais un shell), dossier de travail = dossier de l'outil, les arguments
//!   du plan seulement ; fermé par `kill` de SON processus enfant ;
//! - lancement élevé : `ShellExecuteExW` « runas » sur le modèle EXACT de `gog_installeur.rs` (COM initialisé,
//!   `SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI`, fenêtre de Frogtend en parent, 1223 = Non à l'invite), le handle du
//!   processus GARDÉ jusqu'à la fin de la partie, puis `TerminateProcess` sur CE handle (jamais par un nom, jamais une
//!   seconde invite) ;
//! - signature Authenticode : `Get-AuthenticodeSignature` (statut « Valid » exigé), le chemin passé par une variable
//!   d'environnement ;
//! - .NET Framework 4.5 ou plus : `HKLM\SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full` ▸ `Release` (lecture seule).

use crate::erreurs::{Erreur, Resultat};
use crate::trainers::{LancementEleve, PcTrainer, ProcessusTrainer};
use std::path::Path;
use std::time::Duration;

/// Le vrai PC. `parent` : la fenêtre principale de Frogtend (son HWND en nombre ; 0 : aucune), pour que l'invite de
/// Windows passe au premier plan, rattachée à Frogtend.
#[derive(Clone, Copy, Default)]
pub struct PcWindows {
    pub parent: isize,
}

/// Le script de signature : le chemin passe par une variable d'environnement (jamais dans la ligne de commande).
const SCRIPT_SIGNATURE: &str = "[Console]::OutputEncoding = [Text.Encoding]::UTF8; $s = Get-AuthenticodeSignature -LiteralPath $env:FROGTEND_SIGNE; Write-Output ([string]$s.Status)";

/// La clé de .NET Framework 4 (Microsoft : « Determine which .NET Framework versions are installed ») ; `Release` ≥
/// 378389 = 4.5 ou plus récent.
const CLE_DOTNET: &str = r"SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full";
const DOTNET_45: u32 = 378_389;

/// Les arguments du plan pour `lpParameters` : chacun entre guillemets (le plan n'en permet aucun dedans).
pub fn parametres(arguments: &[String]) -> String {
    arguments.iter().map(|a| format!("\"{a}\"")).collect::<Vec<_>>().join(" ")
}

/// Windows refuse de lancer sans élévation un programme qui l'exige (ERROR_ELEVATION_REQUIRED).
pub const CODE_ELEVATION_REQUISE: i32 = 740;

/// L'erreur d'un lancement normal refusé par Windows : 740 → le trainer demande en fait les droits administrateur
/// (Firehouse l'a décrit sans) ; un autre code : dit par son numéro, jamais un chemin.
pub fn erreur_de_lancement(code: Option<i32>) -> Erreur {
    match code {
        Some(CODE_ELEVATION_REQUISE) => Erreur::Refus(
            "Ce trainer demande en fait les droits administrateur : Frogtend ne l'a pas lancé. Préviens un admin de Firehouse pour qu'il corrige sa description.".into(),
        ),
        c => Erreur::Disque(format!("Windows n'a pas pu lancer le trainer (code {}).", c.unwrap_or(0))),
    }
}

impl PcTrainer for PcWindows {
    fn signature_valide(&self, exe: &Path) -> bool {
        crate::lancement::outil_sans_fenetre("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT_SIGNATURE])
            .env("FROGTEND_SIGNE", exe)
            .output()
            .is_ok_and(|s| s.status.success() && String::from_utf8_lossy(&s.stdout).lines().next().map(str::trim) == Some("Valid"))
    }

    #[cfg(windows)]
    fn dotnet_present(&self) -> bool {
        use windows::core::HSTRING;
        use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD};
        let mut v: u32 = 0;
        let mut taille: u32 = 4;
        // SAFETY: lecture d'un DWORD dans un tampon de 4 octets.
        let lu = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, &HSTRING::from(CLE_DOTNET), &HSTRING::from("Release"), RRF_RT_REG_DWORD, None, Some((&mut v as *mut u32).cast()), Some(&mut taille)) };
        lu.is_ok() && v >= DOTNET_45
    }

    #[cfg(not(windows))]
    fn dotnet_present(&self) -> bool {
        false
    }

    fn lancer(&self, exe: &Path, dossier: &Path, arguments: &[String]) -> Resultat<Box<dyn ProcessusTrainer>> {
        let enfant = std::process::Command::new(exe)
            .current_dir(dossier)
            .args(arguments)
            .spawn()
            .map_err(|e| erreur_de_lancement(e.raw_os_error()))?;
        Ok(Box::new(ProcessusEnfant(enfant)))
    }

    #[cfg(windows)]
    fn lancer_eleve(&self, exe: &Path, dossier: &Path, arguments: &[String]) -> LancementEleve {
        use std::os::windows::ffi::OsStrExt;
        use windows::core::{HRESULT, PCWSTR};
        use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
        use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        // La documentation de ShellExecuteEx demande COM initialisé (STA) sur le fil appelant ; rendu à la fin.
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }.is_ok();
        struct Com(bool);
        impl Drop for Com {
            fn drop(&mut self) {
                if self.0 {
                    unsafe { CoUninitialize() };
                }
            }
        }
        let _com = Com(com);
        let large = |s: &std::ffi::OsStr| s.encode_wide().chain([0]).collect::<Vec<u16>>();
        let (f, p, d) = (large(exe.as_os_str()), large(std::ffi::OsStr::new(&parametres(arguments))), large(dossier.as_os_str()));
        let runas: Vec<u16> = "runas".encode_utf16().chain([0]).collect();
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            // La fenêtre de Frogtend : l'invite de Windows passe devant, rattachée à elle.
            hwnd: windows::Win32::Foundation::HWND(self.parent as *mut core::ffi::c_void),
            // NOCLOSEPROCESS : le handle est GARDÉ (fermeture en fin de partie) ; NO_UI : jamais une boîte d'erreur native.
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI,
            lpVerb: PCWSTR(runas.as_ptr()),
            lpFile: PCWSTR(f.as_ptr()),
            lpParameters: PCWSTR(p.as_ptr()),
            lpDirectory: PCWSTR(d.as_ptr()),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        // 1223 (ERROR_CANCELLED) : la personne a répondu Non à Windows.
        let refus = HRESULT::from_win32(1223);
        match unsafe { ShellExecuteExW(&mut info) } {
            Ok(()) if !info.hProcess.is_invalid() && !info.hProcess.0.is_null() => LancementEleve::Lance(Box::new(ProcessusEleve(info.hProcess.0 as isize))),
            Ok(()) => LancementEleve::Impossible("pas de processus".into()),
            Err(e) if e.code() == refus => LancementEleve::Refuse,
            Err(e) => LancementEleve::Impossible(format!("code 0x{:08X}", e.code().0)),
        }
    }

    #[cfg(not(windows))]
    fn lancer_eleve(&self, _exe: &Path, _dossier: &Path, _arguments: &[String]) -> LancementEleve {
        LancementEleve::Impossible("Windows seulement".into())
    }
}

/// Un trainer lancé normalement : SON processus enfant.
struct ProcessusEnfant(std::process::Child);

impl ProcessusTrainer for ProcessusEnfant {
    fn pid(&self) -> u32 {
        self.0.id()
    }
    fn vivant(&mut self) -> bool {
        matches!(self.0.try_wait(), Ok(None))
    }
    fn terminer(&mut self, attente: Duration) -> bool {
        let _ = self.0.kill();
        let debut = std::time::Instant::now();
        loop {
            if !self.vivant() {
                return true;
            }
            if debut.elapsed() >= attente {
                return false;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// Un trainer élevé : le handle rendu par Windows (gardé, fermé quand ce processus est oublié).
struct ProcessusEleve(isize);

#[cfg(windows)]
impl ProcessusEleve {
    fn handle(&self) -> windows::Win32::Foundation::HANDLE {
        windows::Win32::Foundation::HANDLE(self.0 as *mut core::ffi::c_void)
    }
}

#[cfg(windows)]
impl ProcessusTrainer for ProcessusEleve {
    fn pid(&self) -> u32 {
        unsafe { windows::Win32::System::Threading::GetProcessId(self.handle()) }
    }
    fn vivant(&mut self) -> bool {
        use windows::Win32::Foundation::WAIT_TIMEOUT;
        unsafe { windows::Win32::System::Threading::WaitForSingleObject(self.handle(), 0) == WAIT_TIMEOUT }
    }
    fn terminer(&mut self, attente: Duration) -> bool {
        use windows::Win32::Foundation::WAIT_OBJECT_0;
        use windows::Win32::System::Threading::{TerminateProcess, WaitForSingleObject};
        // Sur CE handle seulement ; un refus d'accès est possible (élevé) : la personne le fermera, c'est dit.
        let _ = unsafe { TerminateProcess(self.handle(), 1) };
        unsafe { WaitForSingleObject(self.handle(), attente.as_millis().min(u128::from(u32::MAX - 1)) as u32) == WAIT_OBJECT_0 }
    }
}

#[cfg(not(windows))]
impl ProcessusTrainer for ProcessusEleve {
    fn pid(&self) -> u32 {
        0
    }
    fn vivant(&mut self) -> bool {
        false
    }
    fn terminer(&mut self, _attente: Duration) -> bool {
        true
    }
}

#[cfg(windows)]
impl Drop for ProcessusEleve {
    fn drop(&mut self) {
        let _ = unsafe { windows::Win32::Foundation::CloseHandle(self.handle()) };
    }
}

// SAFETY : le handle d'un processus est utilisable depuis n'importe quel fil (il n'est jamais partagé, seulement déplacé).
unsafe impl Send for ProcessusEleve {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seule fonction pure du module (rien n'est lancé) : les arguments du plan, chacun entre guillemets.
    #[test]
    fn un_trainer_qui_exige_l_administrateur_se_dit_clairement() {
        let e = erreur_de_lancement(Some(740)).to_string();
        assert!(e.contains("demande en fait les droits administrateur"), "{e}");
        assert!(erreur_de_lancement(Some(2)).to_string().contains("code 2"));
        assert!(erreur_de_lancement(None).to_string().contains("code 0"));
    }

    #[test]
    fn les_arguments_sont_entre_guillemets() {
        assert_eq!(parametres(&[]), "");
        assert_eq!(parametres(&["-x".into(), "a b".into()]), "\"-x\" \"a b\"");
    }
}
