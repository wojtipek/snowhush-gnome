import GLib from 'gi://GLib';

const POLISH = [
    'Śnieg',
    'Snowhush dla GNOME',
    'Bez opadów',
    'Lekki',
    'Umiarkowany',
    'Gęsty',
    'Zmienny',
    'Zdmuchnij śnieg',
    'Gromadzenie',
    'Topnienie',
    'Śnieg na oknach',
    'Płatki nad oknami',
    'Za oknami',
    'Ostrzejszy obraz',
    'Język',
    'Automatycznie',
    'Opcje',
    'Halloween',
    'Wolniej po 5 min bezczynności',
    'Pauza, gdy okno zasłania śnieg',
    'Wolniej na baterii',
    'Jesienne liście',
    'Liście',
    'Zdmuchnij liście',
    'Deszcz',
    'Od 30 października do 1 listopada',
    'Zawsze',
    'Wyłączone',
    'Kwiaty wiśni',
    'Płatki',
    'Zdmuchnij płatki',
    'Mieszane',
    'Intensywność',
    'Zdmuchnij wszystko',
    'Widoczność opadów',
    'Na dole ekranu',
    'Na oknach',
    'Wszędzie',
    'Na tapecie',
    'Bitwa na śnieżki',
    'Zaproś znajomych',
    'Skopiuj link z zaproszeniem',
    'Dołącz ze schowka',
    'Opuść pokój',
    'Kliknij bałwana, żeby rzucić w niego śnieżką',
    'Otwieram pokój…',
    'Dołączam…',
    'Link skopiowany – czekam na znajomych',
    'Wygrywasz!',
    '%s wygrywa!',
    'Ty',
    'Gra przez internet jest teraz niedostępna',
    'Pokój jest pełny',
    'Pokój został zamknięty',
    'Nie udało się połączyć',
    'Link skopiowany',
    'W schowku nie ma linku z zaproszeniem',
    'Nowy Rok',
    'Od 1 grudnia do 8 stycznia',
    'Głębia tapety',
    'Wiatr',
    'Siła',
    'Kierunek',
    'Bezwietrznie',
    'Losowy',
    'Przywróć',
];

export const TRANSLATIONS = {
    en: ['Snow', 'Snowhush for GNOME', 'No snowfall', 'Light', 'Moderate', 'Heavy', 'Variable',
        'Blow the snow away', 'Accumulation', 'Melting', 'Snow on windows', 'Flakes over windows',
        'Behind windows', 'Sharper image', 'Language', 'Automatic', 'Options', 'Halloween', 'Slower after 5 min idle', 'Pause when a window hides the snow', 'Slower on battery', 'Autumn leaves', 'Leaves', 'Blow the leaves away', 'Rain', 'From 30 October to 1 November', 'Always', 'Off', 'Cherry blossom', 'Petals', 'Blow the petals away', 'Mixed', 'Intensity', 'Blow it all away', 'Visibility of what falls', 'At the bottom of the screen', 'On windows', 'Everywhere', 'On the wallpaper', 'Snowball fight', 'Invite friends', 'Copy invite link', 'Join from clipboard', 'Leave room', 'Click a snowman to throw a snowball at him', 'Opening a room…', 'Joining…', 'Link copied – waiting for friends', 'You win!', '%s wins!', 'You', 'Playing online is unavailable for now', 'The room is full', 'The room was closed', 'Couldn’t connect', 'Link copied', 'No invite link in the clipboard', 'New Year', 'From 1 December to 8 January', 'Wallpaper depth', 'Wind', 'Strength', 'Direction', 'Calm', 'Random', 'Reset'],
    ru: ['Снег', 'Snowhush для GNOME', 'Отключить', 'Легкий', 'Средний', 'Мощный', 'Разнообразный',
        'Сдуть снег', 'Сугробы', 'Таяние', 'Снег на окнах', 'Снежинки поверх окон',
        'Позади окон', 'Повышенная чёткость', 'Язык', 'Автоматически', 'Настройки', 'Хеллоуин', 'Медленнее после 5 мин бездействия', 'Пауза, когда окно закрывает снег', 'Медленнее от батареи', 'Осенние листья', 'Листья', 'Сдуть листья', 'Дождь', 'С 30 октября по 1 ноября', 'Всегда', 'Выключено', 'Цветущая вишня', 'Лепестки', 'Сдуть лепестки', 'Смешанные', 'Интенсивность', 'Сдуть всё', 'Видимость осадков', 'Внизу экрана', 'На окнах', 'Везде', 'На обоях', 'Снежки', 'Пригласить друзей', 'Скопировать ссылку-приглашение', 'Войти по ссылке из буфера', 'Покинуть комнату', 'Щёлкните по снеговику, чтобы бросить в него снежок', 'Открываю комнату…', 'Подключаюсь…', 'Ссылка скопирована — ждём друзей', 'Вы победили!', '%s побеждает!', 'Вы', 'Игра по сети сейчас недоступна', 'Комната заполнена', 'Комната закрыта', 'Не удалось подключиться', 'Ссылка скопирована', 'В буфере нет ссылки-приглашения', 'Новый год', 'С 1 декабря по 8 января', 'Глубина обоев', 'Ветер', 'Сила', 'Направление', 'Штиль', 'Случайный', 'Сбросить'],
    es: ['Nieve', 'Snowhush para GNOME', 'Sin nevada', 'Ligera', 'Moderada', 'Intensa', 'Variable',
        'Soplar la nieve', 'Acumulación', 'Deshielo', 'Nieve en las ventanas', 'Copos sobre las ventanas',
        'Detrás de las ventanas', 'Imagen más nítida', 'Idioma', 'Automático', 'Opciones', 'Halloween', 'Más lento tras 5 min de inactividad', 'Pausa cuando una ventana tapa la nieve', 'Más lento con batería', 'Hojas de otoño', 'Hojas', 'Soplar las hojas', 'Lluvia', 'Del 30 de octubre al 1 de noviembre', 'Siempre', 'Desactivado', 'Flor de cerezo', 'Pétalos', 'Soplar los pétalos', 'Mezclado', 'Intensidad', 'Soplarlo todo', 'Visibilidad de lo que cae', 'Abajo de la pantalla', 'En las ventanas', 'En todas partes', 'En el fondo de pantalla', 'Guerra de bolas de nieve', 'Invitar a amigos', 'Copiar enlace de invitación', 'Unirse desde el portapapeles', 'Salir de la sala', 'Haz clic en un muñeco de nieve para lanzarle una bola', 'Abriendo una sala…', 'Uniéndose…', 'Enlace copiado: esperando a tus amigos', '¡Ganaste!', '¡%s gana!', 'Tú', 'Jugar en línea no está disponible por ahora', 'La sala está llena', 'La sala se cerró', 'No se pudo conectar', 'Enlace copiado', 'No hay enlace de invitación en el portapapeles', 'Año Nuevo', 'Del 1 de diciembre al 8 de enero', 'Profundidad del fondo', 'Viento', 'Fuerza', 'Dirección', 'Calma', 'Aleatorio', 'Restablecer'],
    pt: ['Neve', 'Snowhush para GNOME', 'Sem neve', 'Leve', 'Moderada', 'Intensa', 'Variável',
        'Soprar a neve', 'Acúmulo', 'Derretimento', 'Neve nas janelas', 'Flocos sobre as janelas',
        'Atrás das janelas', 'Imagem mais nítida', 'Idioma', 'Automático', 'Opções', 'Halloween', 'Mais lento após 5 min de inatividade', 'Pausa quando uma janela cobre a neve', 'Mais lento na bateria', 'Folhas de outono', 'Folhas', 'Soprar as folhas', 'Chuva', 'De 30 de outubro a 1º de novembro', 'Sempre', 'Desativado', 'Flor de cerejeira', 'Pétalas', 'Soprar as pétalas', 'Misturado', 'Intensidade', 'Soprar tudo', 'Visibilidade do que cai', 'Na parte de baixo da tela', 'Nas janelas', 'Em todo lugar', 'No papel de parede', 'Guerra de bolas de neve', 'Convidar amigos', 'Copiar link de convite', 'Entrar pela área de transferência', 'Sair da sala', 'Clique num boneco de neve para jogar uma bola nele', 'Abrindo uma sala…', 'Entrando…', 'Link copiado – esperando os amigos', 'Você venceu!', '%s venceu!', 'Você', 'Jogar online está indisponível no momento', 'A sala está cheia', 'A sala foi fechada', 'Não foi possível conectar', 'Link copiado', 'Não há link de convite na área de transferência', 'Ano-Novo', 'De 1º de dezembro a 8 de janeiro', 'Profundidade do papel de parede', 'Vento', 'Força', 'Direção', 'Calmaria', 'Aleatório', 'Redefinir'],
    ca: ['Neu', 'Snowhush per a GNOME', 'Sense nevada', 'Lleugera', 'Moderada', 'Intensa', 'Variable',
        'Bufa la neu', 'Acumulació', 'Desglaç', 'Neu a les finestres', 'Flocs sobre les finestres',
        'Darrere les finestres', 'Imatge més nítida', 'Idioma', 'Automàtic', 'Opcions', 'Halloween', 'Més lent després de 5 min d’inactivitat', 'Pausa quan una finestra tapa la neu', 'Més lent amb bateria', 'Fulles de tardor', 'Fulles', 'Bufa les fulles', 'Pluja', 'Del 30 d’octubre a l’1 de novembre', 'Sempre', 'Desactivat', 'Flor de cirerer', 'Pètals', 'Bufa els pètals', 'Barrejat', 'Intensitat', 'Bufa-ho tot', 'Visibilitat del que cau', 'A la part de baix de la pantalla', 'A les finestres', 'Arreu', 'Al fons de pantalla', 'Batalla de boles de neu', 'Convida amics', 'Copia l’enllaç d’invitació', 'Uneix-te des del porta-retalls', 'Surt de la sala', 'Fes clic en un ninot de neu per llançar-li una bola', 'Obrint una sala…', 'Unint-se…', 'Enllaç copiat: esperant els amics', 'Has guanyat!', '%s guanya!', 'Tu', 'Ara no es pot jugar en línia', 'La sala és plena', 'La sala s’ha tancat', 'No s’ha pogut connectar', 'Enllaç copiat', 'No hi ha cap enllaç d’invitació al porta-retalls', 'Any Nou', 'De l\'1 de desembre al 8 de gener', 'Profunditat del fons', 'Vent', 'Força', 'Direcció', 'Calma', 'Aleatori', 'Restableix'],
    de: ['Schnee', 'Snowhush für GNOME', 'Kein Schneefall', 'Leicht', 'Mäßig', 'Stark', 'Wechselnd',
        'Schnee wegpusten', 'Ansammlung', 'Schmelzen', 'Schnee auf Fenstern', 'Flocken über Fenstern',
        'Hinter Fenstern', 'Schärferes Bild', 'Sprache', 'Automatisch', 'Optionen', 'Halloween', 'Langsamer nach 5 Min. Inaktivität', 'Pause, wenn ein Fenster den Schnee verdeckt', 'Langsamer im Akkubetrieb', 'Herbstlaub', 'Laub', 'Laub wegpusten', 'Regen', 'Vom 30. Oktober bis 1. November', 'Immer', 'Aus', 'Kirschblüte', 'Blütenblätter', 'Blütenblätter wegpusten', 'Gemischt', 'Stärke', 'Alles wegpusten', 'Sichtbarkeit des Niederschlags', 'Am unteren Bildschirmrand', 'Auf Fenstern', 'Überall', 'Auf dem Hintergrundbild', 'Schneeballschlacht', 'Freunde einladen', 'Einladungslink kopieren', 'Aus der Zwischenablage beitreten', 'Raum verlassen', 'Klicke auf einen Schneemann, um einen Schneeball auf ihn zu werfen', 'Raum wird geöffnet …', 'Beitreten …', 'Link kopiert – warte auf Freunde', 'Du gewinnst!', '%s gewinnt!', 'Du', 'Online spielen ist gerade nicht verfügbar', 'Der Raum ist voll', 'Der Raum wurde geschlossen', 'Verbindung fehlgeschlagen', 'Link kopiert', 'Kein Einladungslink in der Zwischenablage', 'Neujahr', 'Vom 1. Dezember bis 8. Januar', 'Tiefe des Hintergrundbilds', 'Wind', 'Stärke', 'Richtung', 'Windstill', 'Zufällig', 'Zurücksetzen'],
    cs: ['Sníh', 'Snowhush pro GNOME', 'Bez sněžení', 'Slabé', 'Mírné', 'Husté', 'Proměnlivé',
        'Odfouknout sníh', 'Hromadění', 'Tání', 'Sníh na oknech', 'Vločky nad okny',
        'Za okny', 'Ostřejší obraz', 'Jazyk', 'Automaticky', 'Možnosti', 'Halloween', 'Pomaleji po 5 min nečinnosti', 'Pozastavit, když okno zakryje sníh', 'Pomaleji na baterii', 'Podzimní listí', 'Listí', 'Odfouknout listí', 'Déšť', 'Od 30. října do 1. listopadu', 'Vždy', 'Vypnuto', 'Třešňové květy', 'Okvětní lístky', 'Odfouknout okvětní lístky', 'Smíšené', 'Intenzita', 'Odfouknout vše', 'Viditelnost srážek', 'Dole na obrazovce', 'Na oknech', 'Všude', 'Na tapetě', 'Koulovačka', 'Pozvat přátele', 'Zkopírovat odkaz s pozvánkou', 'Připojit se ze schránky', 'Opustit místnost', 'Klikni na sněhuláka a hoď po něm kouli', 'Otevírám místnost…', 'Připojuji se…', 'Odkaz zkopírován – čekám na přátele', 'Vyhráváš!', '%s vyhrává!', 'Ty', 'Hra přes internet teď není dostupná', 'Místnost je plná', 'Místnost byla zavřena', 'Nepodařilo se připojit', 'Odkaz zkopírován', 'Ve schránce není odkaz s pozvánkou', 'Nový rok', 'Od 1. prosince do 8. ledna', 'Hloubka tapety', 'Vítr', 'Síla', 'Směr', 'Bezvětří', 'Náhodný', 'Obnovit'],
    sk: ['Sneh', 'Snowhush pre GNOME', 'Bez sneženia', 'Slabé', 'Mierne', 'Husté', 'Premenlivé',
        'Odfúknuť sneh', 'Hromadenie', 'Topenie', 'Sneh na oknách', 'Vločky nad oknami',
        'Za oknami', 'Ostrejší obraz', 'Jazyk', 'Automaticky', 'Možnosti', 'Halloween', 'Pomalšie po 5 min nečinnosti', 'Pozastaviť, keď okno zakryje sneh', 'Pomalšie na batérii', 'Jesenné lístie', 'Lístie', 'Odfúknuť lístie', 'Dážď', 'Od 30. októbra do 1. novembra', 'Vždy', 'Vypnuté', 'Čerešňové kvety', 'Okvetné lístky', 'Odfúknuť okvetné lístky', 'Zmiešané', 'Intenzita', 'Odfúknuť všetko', 'Viditeľnosť zrážok', 'Dole na obrazovke', 'Na oknách', 'Všade', 'Na tapete', 'Guľovačka', 'Pozvať priateľov', 'Skopírovať odkaz s pozvánkou', 'Pripojiť sa zo schránky', 'Opustiť miestnosť', 'Klikni na snehuliaka a hoď po ňom guľu', 'Otváram miestnosť…', 'Pripájam sa…', 'Odkaz skopírovaný – čakám na priateľov', 'Vyhrávaš!', '%s vyhráva!', 'Ty', 'Hra cez internet teraz nie je dostupná', 'Miestnosť je plná', 'Miestnosť bola zatvorená', 'Nepodarilo sa pripojiť', 'Odkaz skopírovaný', 'V schránke nie je odkaz s pozvánkou', 'Nový rok', 'Od 1. decembra do 8. januára', 'Hĺbka tapety', 'Vietor', 'Sila', 'Smer', 'Bezvetrie', 'Náhodný', 'Obnoviť'],
    uk: ['Сніг', 'Snowhush для GNOME', 'Без снігопаду', 'Слабкий', 'Помірний', 'Сильний', 'Мінливий',
        'Здути сніг', 'Накопичення', 'Танення', 'Сніг на вікнах', 'Сніжинки над вікнами',
        'За вікнами', 'Чіткіше зображення', 'Мова', 'Автоматично', 'Параметри', 'Гелловін', 'Повільніше після 5 хв бездіяльності', 'Пауза, коли вікно закриває сніг', 'Повільніше від батареї', 'Осіннє листя', 'Листя', 'Здути листя', 'Дощ', 'З 30 жовтня до 1 листопада', 'Завжди', 'Вимкнено', 'Цвіт вишні', 'Пелюстки', 'Здути пелюстки', 'Змішане', 'Інтенсивність', 'Здути все', 'Видимість опадів', 'Унизу екрана', 'На вікнах', 'Скрізь', 'На шпалерах', 'Сніжки', 'Запросити друзів', 'Скопіювати посилання-запрошення', 'Приєднатися з буфера', 'Вийти з кімнати', 'Клацніть на сніговика, щоб кинути в нього сніжку', 'Відкриваю кімнату…', 'Приєднуюся…', 'Посилання скопійовано — чекаємо друзів', 'Ви перемогли!', '%s перемагає!', 'Ви', 'Гра через інтернет зараз недоступна', 'Кімната заповнена', 'Кімнату закрито', 'Не вдалося під’єднатися', 'Посилання скопійовано', 'У буфері немає посилання-запрошення', 'Новий рік', 'З 1 грудня до 8 січня', 'Глибина шпалер', 'Вітер', 'Сила', 'Напрямок', 'Штиль', 'Випадковий', 'Скинути'],
    lt: ['Sniegas', 'Snowhush GNOME aplinkai', 'Be snygio', 'Silpnas', 'Vidutinis', 'Smarkus', 'Kintamas',
        'Nupūsti sniegą', 'Kaupimasis', 'Tirpimas', 'Sniegas ant langų', 'Snaigės virš langų',
        'Už langų', 'Ryškesnis vaizdas', 'Kalba', 'Automatiškai', 'Parinktys', 'Helovinas', 'Lėčiau po 5 min neveiklos', 'Pauzė, kai langas uždengia sniegą', 'Lėčiau naudojant bateriją', 'Rudens lapai', 'Lapai', 'Nupūsti lapus', 'Lietus', 'Nuo spalio 30 iki lapkričio 1 d.', 'Visada', 'Išjungta', 'Vyšnių žiedai', 'Žiedlapiai', 'Nupūsti žiedlapius', 'Mišrūs', 'Intensyvumas', 'Nupūsti viską', 'Kritulių matomumas', 'Ekrano apačioje', 'Ant langų', 'Visur', 'Ant darbalaukio fono', 'Mūšis sniego gniūžtėmis', 'Pakviesti draugus', 'Kopijuoti kvietimo nuorodą', 'Prisijungti iš iškarpinės', 'Palikti kambarį', 'Spustelėkite senį besmegenį, kad mestumėte į jį gniūžtę', 'Atidaromas kambarys…', 'Jungiamasi…', 'Nuoroda nukopijuota – laukiama draugų', 'Jūs laimėjote!', '%s laimi!', 'Jūs', 'Žaisti internetu dabar negalima', 'Kambarys pilnas', 'Kambarys uždarytas', 'Nepavyko prisijungti', 'Nuoroda nukopijuota', 'Iškarpinėje nėra kvietimo nuorodos', 'Naujieji metai', 'Nuo gruodžio 1 iki sausio 8 d.', 'Fono gylis', 'Vėjas', 'Stiprumas', 'Kryptis', 'Štilis', 'Atsitiktinis', 'Atstatyti'],
    hu: ['Hó', 'Snowhush GNOME-hoz', 'Nincs havazás', 'Gyenge', 'Mérsékelt', 'Erős', 'Változó',
        'Hó elfújása', 'Felhalmozódás', 'Olvadás', 'Hó az ablakokon', 'Pelyhek az ablakok felett',
        'Ablakok mögött', 'Élesebb kép', 'Nyelv', 'Automatikus', 'Beállítások', 'Halloween', 'Lassabb 5 perc tétlenség után', 'Szünet, ha ablak takarja a havat', 'Lassabb akkumulátorról', 'Őszi levelek', 'Levelek', 'Levelek elfújása', 'Eső', 'Október 30-tól november 1-ig', 'Mindig', 'Kikapcsolva', 'Cseresznyevirág', 'Szirmok', 'Szirmok elfújása', 'Vegyes', 'Intenzitás', 'Mindent elfúj', 'A hulló dolgok láthatósága', 'A képernyő alján', 'Az ablakokon', 'Mindenhol', 'A háttérképen', 'Hógolyócsata', 'Barátok meghívása', 'Meghívó link másolása', 'Csatlakozás a vágólapról', 'Szoba elhagyása', 'Kattints egy hóemberre, hogy hógolyót dobj rá', 'Szoba megnyitása…', 'Csatlakozás…', 'Link másolva – várakozás a barátokra', 'Nyertél!', '%s nyert!', 'Te', 'Az online játék most nem érhető el', 'A szoba megtelt', 'A szobát bezárták', 'Nem sikerült csatlakozni', 'Link másolva', 'Nincs meghívó link a vágólapon', 'Újév', 'December 1-jétől január 8-ig', 'A háttérkép mélysége', 'Szél', 'Erősség', 'Irány', 'Szélcsend', 'Véletlenszerű', 'Visszaállítás'],
    hr: ['Snijeg', 'Snowhush za GNOME', 'Bez snijega', 'Slab', 'Umjeren', 'Jak', 'Promjenjiv',
        'Otpuhni snijeg', 'Gomilanje', 'Otapanje', 'Snijeg na prozorima', 'Pahulje iznad prozora',
        'Iza prozora', 'Oštrija slika', 'Jezik', 'Automatski', 'Opcije', 'Noć vještica', 'Sporije nakon 5 min neaktivnosti', 'Pauza kad prozor prekrije snijeg', 'Sporije na bateriji', 'Jesensko lišće', 'Lišće', 'Otpuhni lišće', 'Kiša', 'Od 30. listopada do 1. studenoga', 'Uvijek', 'Isključeno', 'Cvijet trešnje', 'Latice', 'Otpuhni latice', 'Miješano', 'Jačina', 'Otpuhni sve', 'Vidljivost oborina', 'Na dnu zaslona', 'Na prozorima', 'Svugdje', 'Na pozadini', 'Grudanje', 'Pozovi prijatelje', 'Kopiraj poveznicu za poziv', 'Pridruži se iz međuspremnika', 'Napusti sobu', 'Klikni na snjegovića da ga pogodiš grudom', 'Otvaram sobu…', 'Pridružujem se…', 'Poveznica kopirana – čekam prijatelje', 'Pobijedio si!', '%s pobjeđuje!', 'Ti', 'Igra preko interneta trenutačno nije dostupna', 'Soba je puna', 'Soba je zatvorena', 'Povezivanje nije uspjelo', 'Poveznica kopirana', 'U međuspremniku nema poveznice za poziv', 'Nova godina', 'Od 1. prosinca do 8. siječnja', 'Dubina pozadine', 'Vjetar', 'Jačina', 'Smjer', 'Bez vjetra', 'Nasumično', 'Vrati'],
    eo: ['Neĝo', 'Snowhush por GNOME', 'Sen neĝado', 'Malforta', 'Modera', 'Forta', 'Varia',
        'Forblovi la neĝon', 'Amasiĝo', 'Degelo', 'Neĝo sur fenestroj', 'Flokoj super fenestroj',
        'Malantaŭ fenestroj', 'Pli akra bildo', 'Lingvo', 'Aŭtomate', 'Agordoj', 'Halovino', 'Pli malrapide post 5 min da neaktiveco', 'Paŭzo, kiam fenestro kovras la neĝon', 'Pli malrapide per baterio', 'Aŭtunaj folioj', 'Folioj', 'Forblovi la foliojn', 'Pluvo', 'De la 30-a de oktobro ĝis la 1-a de novembro', 'Ĉiam', 'Malŝaltita', 'Ĉerizaj floroj', 'Petaloj', 'Forblovi la petalojn', 'Miksite', 'Intenso', 'Forblovi ĉion', 'Videbleco de tio, kio falas', 'Ĉe la malsupro de la ekrano', 'Sur fenestroj', 'Ĉie', 'Sur la ekranfono', 'Neĝbulbatalo', 'Inviti amikojn', 'Kopii invitan ligilon', 'Aliĝi el la tondujo', 'Forlasi la ĉambron', 'Alklaku neĝhomon por ĵeti neĝbulon al li', 'Malfermante ĉambron…', 'Aliĝante…', 'Ligilo kopiita – atendante amikojn', 'Vi venkas!', '%s venkas!', 'Vi', 'Reta ludado nun ne disponeblas', 'La ĉambro estas plena', 'La ĉambro fermiĝis', 'Ne eblis konektiĝi', 'Ligilo kopiita', 'Neniu invita ligilo en la tondujo', 'Novjaro', 'De la 1-a de decembro ĝis la 8-a de januaro', 'Profundo de la ekranfono', 'Vento', 'Forto', 'Direkto', 'Senvento', 'Hazarda', 'Restarigi'],
    la: ['Nix', 'Snowhush ad GNOME', 'Sine nive', 'Levis', 'Modica', 'Densa', 'Varia',
        'Nivem diffla', 'Cumulatio', 'Liquefactio', 'Nix in fenestris', 'Flocci super fenestras',
        'Post fenestras', 'Imago acrior', 'Lingua', 'Sponte', 'Optiones', 'Halloween', 'Tardius post 5 min otii', 'Pausa cum fenestra nivem tegit', 'Tardius cum pila electrica', 'Folia autumnalia', 'Folia', 'Folia diffla', 'Pluvia', 'A die XXX Octobris ad diem I Novembris', 'Semper', 'Exstinctum', 'Flores cerasi', 'Petala', 'Petala diffla', 'Mixta', 'Vis', 'Omnia diffla', 'Quae cadunt quam conspicua', 'In imo scrinio', 'In fenestris', 'Ubique', 'In imagine fundi', 'Pugna nivalis', 'Amicos invita', 'Nexum invitationis exscribe', 'Ex tabula intra', 'Conclave relinque', 'Hominem nivalem preme ut pilam nivis in eum iacias', 'Conclave aperitur…', 'Intratur…', 'Nexus exscriptus – amicos exspectamus', 'Vicisti!', '%s vincit!', 'Tu', 'Ludus per interretem nunc non praesto est', 'Conclave plenum est', 'Conclave clausum est', 'Conecti non potuit', 'Nexus exscriptus', 'Nullus nexus invitationis in tabula', 'Annus Novus', 'A Kalendis Decembribus ad diem VIII Ianuarii', 'Altitudo imaginis', 'Ventus', 'Vis', 'Directio', 'Tranquillitas', 'Fortuitus', 'Restituere'],
};

const FALLBACK = 'la';

export const LANGUAGES = [
    ['pl', 'Polski'],
    ['en', 'English (UK)'],
    ['ru', 'Русский'],
    ['es', 'Español (México)'],
    ['pt', 'Português (Brasil)'],
    ['ca', 'Català'],
    ['de', 'Deutsch'],
    ['cs', 'Čeština'],
    ['sk', 'Slovenčina'],
    ['uk', 'Українська'],
    ['lt', 'Lietuvių'],
    ['hu', 'Magyar'],
    ['hr', 'Hrvatski'],
    ['eo', 'Esperanto'],
    ['la', 'Latina'],
];

export function pickLanguage(names) {
    for (const name of names) {
        const base = name.split(/[._@]/)[0].toLowerCase();
        if (!base || base === 'c' || base === 'posix')
            continue;
        if (base === 'pl')
            return null;
        if (base in TRANSLATIONS)
            return base;
    }
    return FALLBACK;
}

let table = new Map();

let current = 'pl';

export function currentLanguage() {
    return current;
}

export function setLanguage(code) {
    let language;
    if (code === 'pl')
        language = null;
    else if (code in TRANSLATIONS)
        language = code;
    else
        language = pickLanguage(GLib.get_language_names());
    table = new Map();
    current = language ?? 'pl';
    if (language)
        POLISH.forEach((text, i) => table.set(text, TRANSLATIONS[language][i]));
}

setLanguage('');

export function _(text) {
    return table.get(text) ?? text;
}

export {POLISH};
