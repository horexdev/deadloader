import { FluentResource } from '@fluent/bundle';
import type { Message } from '@fluent/bundle';
import { describe, expect, it } from 'vitest';
import { LANGS, type Lang } from './languages';

// What the user is told says what it means for them and what to do. The technical cause (a status code, a checksum, a
// redirect, a limit nobody can change) is in the log entry "Details" leads to, never in the text.

type Pattern = NonNullable<Message['value']>;

const sources = import.meta.glob<string>('./locales/*/*.ftl', { query: '?raw', import: 'default', eager: true });

/** Words of the machinery that are the same in every language. */
const EVERYWHERE = [
  /https?/i,
  /\b(TLS|SSL|DNS|TCP|URL|MIME|API|JSON|MD5|SHA-?\d*|CRC)\b/i,
  /\b[1-5]\d\d\b/,
  /os error/i,
  /manifest/i,
  /checksum/i,
  /(?<!\p{L})hash/iu,
];

/** The words of each language for: server, host, checksum, redirect, compression, session, process, request, memory. */
const WORDS: Record<Lang, RegExp> = {
  en: /server|(?<!\p{L})host|redirect|compress|(?<!\p{L})session|(?<!\p{L})process|(?<!\p{L})requests?(?!\p{L})|(?<!\p{L})memory|placeholder|the connection/iu,
  ru: /сервер|(?<!\p{L})хост|контрольн\p{L}* сумм|х[еэ]ш|перенаправ|сжат|сжим|манифест|(?<!\p{L})сесси|процесс|(?<!\p{L})запрос|памят|заглушк/iu,
  uk: /сервер|(?<!\p{L})хост|контрольн\p{L}* сум|(?<!\p{L})[хг]еш|пере(спрям|направ)|стисн|стиск|маніфест|(?<!\p{L})сесі|процес|(?<!\p{L})запит(?!а)|пам['’]ят|заглушк/iu,
  de: /server|(?<!\p{L})hosts?|prüfsumme|umgeleitet|umleit|weiterleit|komprimier|kompression|sitzung|prozess|(?<!\p{L})anfrage|arbeitsspeicher|platzhalter/iu,
  fr: /serveur|(?<!\p{L})hôte|somme de contrôle|redirec|redirig|compress|(?<!\p{L})session|processus|requête|mémoire|espace réservé/iu,
  'es-ES': /servidor|(?<!\p{L})hosts?(?!\p{L})|suma de (verificación|comprobación|control)|redirec|redirig|compres|(?<!\p{L})sesión|proceso|solicitud|petici|memoria|marcador de posición/iu,
  'es-419': /servidor|(?<!\p{L})hosts?(?!\p{L})|suma de (verificación|comprobación|control)|redirec|redirig|compres|(?<!\p{L})sesión|proceso|solicitud|petici|memoria|marcador de posición/iu,
  'pt-BR': /servidor|(?<!\p{L})hosts?(?!\p{L})|soma de verificação|redirec|comprimid|compress|(?<!\p{L})sessão|processo|solicitaç|requisiç|memória|espaço reservado/iu,
  it: /(?<!\p{L})server|(?<!\p{L})host|somma di controllo|reindirizz|compress|(?<!\p{L})sessione|(?<!\p{L})processo|richiest[ae](?!\p{L})|memoria|segnaposto/iu,
  pl: /serwer|(?<!\p{L})host|sum\p{L}* kontroln|przekierow|skompres|kompres|(?<!\p{L})sesj|(?<!\p{L})proces|żąda|pamięci|zastępcz/iu,
  cs: /server|hostitel|kontrolní souč|přesměr|kompri|(?<!\p{L})relac|(?<!\p{L})proces|požadav|paměti|zástupn/iu,
  tr: /sunucu|ana bilgisayar|sağlama|yönlendir|sıkıştır|oturum|(?<!\p{L})süreç|(?<!\p{L})iste(k|ğ)|bellek|yer tutucu/iu,
  id: /(?<!\p{L})server|(?<!\p{L})host|pengalihan|dialihkan|mengalihkan|kompres|(?<!\p{L})sesi(?!\p{L})|(?<!\p{L})proses|permintaan|memori|placeholder/iu,
  ja: /サーバー|ホスト|チェックサム|ハッシュ|リダイレクト|圧縮率|圧縮形式|マニフェスト|セッション|プロセス|リクエスト|メモリ|プレースホルダー/u,
  ko: /서버|호스트|체크섬|해시|리디렉션|압축률|압축되어|압축 방식|매니페스트|세션|프로세스|요청|메모리|자리 표시자/u,
  'zh-Hans': /服务器|主机|校验|哈希|重定向|压缩比|压缩算法|清单|会话|进程|请求|内存|占位/u,
};

/** The name of a file a person can look for may contain any of these. */
const FILE_NAME = /[\w-]+(\.[\w-]+)*\.(json|bak|gi|vpk|exe)(?!\w)/g;

/** Values of the core's messages that only the log entry shows. */
const LOG_ONLY = ['status', 'host', 'from', 'location', 'expected', 'actual', 'line', 'column', 'detail', 'needed_memory'];

function walk(pattern: Pattern): { text: string[]; variables: string[] } {
  const found = { text: [] as string[], variables: [] as string[] };
  const visit = (p: Pattern): void => {
    if (typeof p === 'string') {
      found.text.push(p);
      return;
    }
    for (const element of p) {
      if (typeof element === 'string') {
        found.text.push(element);
      } else if (element.type === 'var') {
        found.variables.push(element.name);
      } else if (element.type === 'str') {
        found.text.push(element.value);
      } else if (element.type === 'select') {
        element.variants.forEach((v) => visit(v.value));
      }
    }
  };
  visit(pattern);
  return found;
}

/** Every text of a file, with where it is. */
function texts(lang: Lang, file: string): { where: string; text: string[]; variables: string[] }[] {
  const body = new FluentResource(sources[`./locales/${lang}/${file}`] ?? '').body as Message[];
  return body.flatMap((message) => [
    ...(message.value === null ? [] : [{ where: message.id, ...walk(message.value) }]),
    ...Object.entries(message.attributes).map(([name, p]) => ({ where: `${message.id}.${name}`, ...walk(p) })),
  ]);
}

function offences(lang: Lang, entries: ReturnType<typeof texts>, patterns: RegExp[]): string[] {
  return entries.flatMap(({ where, text }) =>
    text.flatMap((piece) => {
      const plain = piece.replace(FILE_NAME, '');
      return patterns
        .map((p) => p.exec(plain)?.[0])
        .filter((word) => word !== undefined)
        .map((word) => `${lang} ${where}: “${word}” in “${piece.trim()}”`);
    }),
  );
}

describe.each(LANGS)('the messages in %s', (lang) => {
  const messages = texts(lang, 'messages.ftl');

  it('name no servers, codes, checksums or other machinery', () => {
    expect(messages.length).toBeGreaterThan(50);
    expect(offences(lang, messages, [...EVERYWHERE, WORDS[lang]])).toEqual([]);
  });

  it('show no value that only the log needs', () => {
    const shown = messages
      .flatMap((m) => m.variables.filter((v) => LOG_ONLY.includes(v)).map((v) => `${m.where} $${v}`))
      // The one exception: whether to allow this site is the user's decision, and they type its name into Settings.
      .filter((found) => found !== 'e16 $host');
    expect(shown).toEqual([]);
  });

  it('are calm: no exclamation marks, no dashes as connectors', () => {
    expect(offences(lang, messages, [/[!！]/, /\s—|—\s|——/])).toEqual([]);
  });
});

/** The same rule for the texts elsewhere that explain a file or a picture. The network list, the first-run wizard and
 *  the entries of the Activity screen keep their own words. */
const ELSEWHERE: readonly [file: string, ids: readonly string[]][] = [
  ['library.ftl', ['library-linked', 'library-copied', 'library-identical']],
  ['downloads.ftl', ['downloads-verifying-note']],
  ['activity.ftl', ['activity-hosts-label', 'activity-hosts-contacted', 'activity-never-contacted', 'activity-blocked-short']],
  ['catalog.ftl', ['catalog-image-title', 'catalog-image-body-after', 'catalog-image-note', 'catalog-image-always']],
  [
    'settings.ftl',
    [
      'settings-description-images-help',
      'settings-prechecked',
      'settings-prechecked-help',
      'settings-hosts',
      'settings-hosts-help',
      'settings-hosts-none',
    ],
  ],
];

const HOST_OR_CHECKSUM: Record<Lang, RegExp> = {
  en: /(?<!\p{L})hosts?(?!\p{L})|checksum/iu,
  ru: /(?<!\p{L})хост|контрольн\p{L}* сумм/iu,
  uk: /(?<!\p{L})хост|контрольн\p{L}* сум/iu,
  de: /(?<!\p{L})hosts?(?!\p{L})|prüfsumme/iu,
  fr: /(?<!\p{L})hôte|somme de contrôle/iu,
  'es-ES': /(?<!\p{L})(hosts?|servidor\p{L}*)(?!\p{L})|suma de/iu,
  'es-419': /(?<!\p{L})(hosts?|servidor\p{L}*)(?!\p{L})|suma de/iu,
  'pt-BR': /(?<!\p{L})(hosts?|servidor\p{L}*)(?!\p{L})|soma de verificação|checksum/iu,
  it: /(?<!\p{L})(host|server)(?!\p{L})|checksum|somma di controllo/iu,
  pl: /(?<!\p{L})(host|serwer)|sum\p{L}* kontroln/iu,
  cs: /hostitel|server|kontrolní souč/iu,
  tr: /sunucu|ana bilgisayar|sağlama/iu,
  id: /(?<!\p{L})(host|server)|checksum/iu,
  ja: /ホスト|サーバー|チェックサム/u,
  ko: /호스트|서버|체크섬/u,
  'zh-Hans': /主机|服务器|校验/u,
};

describe.each(LANGS)('the notes of the screens in %s', (lang) => {
  it('speak of sites and files, not of hosts and checksums', () => {
    for (const [file, ids] of ELSEWHERE) {
      const entries = texts(lang, file).filter((e) => ids.includes(e.where));
      expect(entries.map((e) => e.where).sort(), file).toEqual([...ids].sort());
      expect(offences(lang, entries, [HOST_OR_CHECKSUM[lang]])).toEqual([]);
    }
  });
});
