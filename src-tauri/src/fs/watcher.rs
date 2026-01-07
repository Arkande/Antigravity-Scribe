use log::{debug, error, info};
use notify::{
    Event, RecommendedWatcher, RecursiveMode, Result as NotifyResult, Watcher as NotifyWatcher,
};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver};

// GEN02 : Commentaire en français
/// Structure gérant la surveillance des fichiers du projet.
pub struct Watcher {
    // Le watcher de la librairie notify
    // On le garde dans la struct pour qu'il ne soit pas drop
    _watcher: RecommendedWatcher,
    // Le receiver pour recevoir les évènements
    mReceiver: Receiver<NotifyResult<Event>>,
}

impl Watcher {
    // GEN02 : Commentaire en français
    /// Initialise le watcher sur le chemin racine spécifié.
    /// Utilise un channel pour transmettre les évènements.
    pub fn new(pRoot: &Path) -> anyhow::Result<Self> {
        info!("E>> Watcher::new pRoot={:?}", pRoot);

        let (tx, rx) = channel();

        // Configuration du watcher avec debouncing (via la config par défaut ou manuelle si besoin)
        // Note: notify 6.0 gère différemment le debouncing, ici on utilise le watcher par défaut.
        let mut watcher = notify::recommended_watcher(move |res| {
            tx.send(res).unwrap();
        })?;

        // Lancement de la surveillance récursive
        watcher.watch(pRoot, RecursiveMode::Recursive)?;

        Ok(Watcher {
            _watcher: watcher,
            mReceiver: rx,
        })
    }

    /// Boucle d'écoute des changements (bloquante ou à lancer dans un thread).
    /// Pour l'instant, on implémente une méthode simple qui poll les évènements.
    pub fn poll(&self) {
        // Cette méthode est juste un exemple d'utilisation synchrone
        // Dans une vraie app, on ferait ça dans un thread séparé ou via une boucle d'event loop
        loop {
            match self.mReceiver.recv() {
                Ok(res) => match res {
                    Ok(event) => {
                        debug!("File event: {:?}", event);
                        // TODO: Filtrer et traiter l'évènement
                        // ex: Si c'est un .md, recharger le frontmatter
                        // Si c'est project.yml, recharger tout le project
                    }
                    Err(e) => error!("Watch error: {:?}", e),
                },
                Err(e) => {
                    error!("Channel error: {:?}", e);
                    break;
                }
            }
        }
    }
}
