/**
 * Nama berkas → ikon jenis berkas. Tabel dan urutannya disalin dari `fileIconName()` di
 * `openidea/src/ui/icons.tsx`: nama persis, pola nama, akhiran dua bagian (`gradle.kts`),
 * baru akhiran biasa. Berkas tanpa akhiran dianggap teks.
 */
import type { NamaIkon } from './iconNames';

/** `ikon: "a b c"` → `{ a: ikon, b: ikon, c: ikon }`. */
function tabel(kelompok: Partial<Record<NamaIkon, string>>): Record<string, NamaIkon> {
	const hasil: Record<string, NamaIkon> = {};
	for (const [ikon, kunci] of Object.entries(kelompok) as [NamaIkon, string][]) {
		for (const k of kunci.split(/\s+/)) if (k) hasil[k] = ikon;
	}
	return hasil;
}

/** Nama berkas, huruf kecil. */
const NAMA = tabel({
	'file-docker': 'dockerfile containerfile',
	'file-makefile': 'makefile gnumakefile bsdmakefile makefile.am makefile.in kbuild',
	'file-cmake': 'cmakelists.txt cmakecache.txt',
	'file-perl': 'makefile.pl build.pl cpanfile',
	'file-git': '.gitattributes .gitmodules .gitconfig .git-blame-ignore-revs .mailmap .worktreeinclude',
	'file-ignored':
		'.gitignore .gitignore_global .dockerignore .npmignore .prettierignore .eslintignore .stylelintignore .hgignore .ignore .rgignore ' +
		'.fdignore .helmignore .vscodeignore .gcloudignore .slugignore .cfignore .bzrignore .containerignore',
	'file-config':
		'.editorconfig justfile procfile .npmrc .nvmrc .yarnrc .node-version .python-version .ruby-version ' +
		'.tool-versions .browserslistrc .pypirc .flake8 .pylintrc pylintrc setup.cfg tox.ini pytest.ini mypy.ini ' +
		'.coveragerc .hgrc hgrc credentials .jshintrc .gemrc .clang-format .clang-tidy .clangd .watchmanconfig .arcconfig',
	'file-npm': 'package.json',
	'file-lock':
		'package-lock.json npm-shrinkwrap.json pnpm-lock.yaml bun.lockb deno.lock go.sum go.work.sum package.resolved',
	'file-cargo': 'cargo.toml',
	'file-cargo-lock': 'cargo.lock',
	'file-gomod': 'go.mod',
	'file-gowork': 'go.work',
	'file-pyproject': 'pyproject.toml',
	'file-pipenv': 'pipfile',
	'file-python': 'sconstruct sconscript',
	'file-ruby':
		'gemfile rakefile podfile vagrantfile brewfile guardfile fastfile appfile capfile dangerfile steepfile ' +
		'.irbrc .pryrc',
	'file-shell':
		'.bashrc .bash_profile .bash_login .bash_logout .bash_aliases .profile .zshrc .zshenv .zprofile .zlogin ' +
		'.zlogout .kshrc pkgbuild apkbuild .envrc',
	'file-dotenv': '.flaskenv',
	'file-gradle': 'gradlew',
	'file-maven': 'pom.xml mvnw',
	'file-jenkins': 'jenkinsfile',
	'file-bazel': 'build workspace .bazelrc .bazelversion',
	'file-terraform': '.terraformrc terraform.rc',
	'file-clojure': 'deps.edn project.clj bb.edn',
	'file-erlang': 'rebar.config sys.config',
	'file-r': '.rprofile',
	'file-lua': '.luacheckrc',
	'file-yaml': 'citation.cff',
	'file-manifest': 'manifest.mf',
	'file-readme': 'readme readme.txt',
	'file-text': 'authors notice codeowners contributors changelog'
});

/** Pola nama, dicoba berurutan (nama huruf kecil). */
const POLA: readonly (readonly [RegExp, NamaIkon])[] = [
	[/\.(dockerignore|containerignore)$/, 'file-ignored'],
	[/^(dockerfile|containerfile)[.-]/, 'file-docker'],
	[/^.*compose.*\.ya?ml$/, 'file-docker'],
	[/^\.env(\.|$)/, 'file-dotenv'],
	[/^(licen[cs]e|copying)(-[\w.-]+|\.(md|txt|rst))?$/, 'file-license'],
	[/^requirements([.-][\w.-]*)?\.(txt|in)$/, 'file-requirements'],
	[/^(ts|js)config(\.[\w-]+)?\.json$/, 'file-config'],
	[/\.config\.[cm]?[jt]s$/, 'file-config'],
	[/^\.(eslintrc|prettierrc|stylelintrc|babelrc|swcrc|lintstagedrc|commitlintrc|markdownlintrc)(\.|$)/, 'file-config']
];

/** Akhiran huruf kecil, termasuk yang dua bagian (`gradle.kts`). */
const AKHIRAN = tabel({
	'file-python': 'py pyi pyw pyx pxd',
	'file-jupyter': 'ipynb',
	'file-js': 'js mjs cjs',
	'file-jsx': 'jsx',
	'file-ts': 'ts mts cts',
	'file-tsx': 'tsx',
	'file-arkts': 'ets',
	'file-vue': 'vue',
	'file-svelte': 'svelte',
	'file-jsp': 'jsp jspx jspf jsph tag tagf tagx',
	'file-gsp': 'gsp',
	'file-razor': 'cshtml razor',
	'file-freemarker': 'ftl ftlh ftlx',
	'file-t4': 'tt ttinclude',
	'file-cfml': 'cfc cfm cfs',
	'file-astro': 'astro',
	'file-json':
		'json jsonc json5 jsonl ndjson geojson topojson webmanifest har avsc code-workspace code-snippets map uproject uplugin xcstrings asmdef asmref',
	'file-md': 'md mdx markdown mdown mkd mkdn mdwn ronn workbook',
	'file-word': 'doc docx rtf odt',
	'file-pdf': 'pdf',
	'file-rst': 'rst',
	'file-yaml': 'yaml yml asset scene unity prefab mat anim controller overridecontroller lighting shadervariants',
	'file-toml': 'toml',
	'file-text': 'txt text',
	'file-log': 'log',
	'file-csv': 'csv tsv',
	'file-html': 'html htm shtml html.tmpl djhtml jinja jinja2 j2 twig',
	'file-xhtml': 'xhtml',
	'file-css': 'css pcss postcss',
	'file-uss': 'uss',
	'file-less': 'less',
	'file-sass': 'sass',
	'file-scss': 'scss',
	'file-xml':
		'xml xsl xslt plist entitlements xcprivacy csproj fsproj vbproj esproj sqlproj vcxproj dcproj shproj proj slnx props targets nuspec xaml axaml resx wsdl fxml iml jnlp rss atom ' +
		'xliff xlf storyboard xib tld pom',
	'file-xsd': 'xsd',
	'file-uxml': 'uxml',
	'file-shell': 'sh bash zsh ksh ash dash bats fish command',
	'file-powershell': 'ps1 psm1 psd1 pssc psrc',
	'file-windows': 'bat cmd exe',
	'file-sql': 'sql ddl dml psql pgsql mysql',
	'file-graphql': 'graphql graphqls gql',
	'file-proto': 'proto txtpb textproto pbtxt textpb',
	'file-image': 'png jpg jpeg gif svg webp ico icns bmp tif tiff avif',
	'file-archive': 'zip tar gz tgz bz2 xz zst 7z rar jar war whl egg',
	'file-config': 'ini cfg conf cnf inf reg url desktop service socket timer config xcconfig',
	'file-dotenv': 'env',
	'file-lock': 'lock lockb',
	'file-ignored': 'dockerignore gitignore',
	'file-properties': 'properties prefs strings',
	'file-font': 'ttf otf woff woff2',
	'file-patch': 'patch diff rej',
	'file-java': 'java',
	'file-class': 'class',
	'file-kotlin': 'kt',
	'file-kotlin-script': 'kts',
	'file-groovy': 'groovy gvy gy gsh',
	'file-gradle': 'gradle',
	'file-gradle-kts': 'gradle.kts',
	'file-scala': 'scala sc sbt mill',
	'file-php': 'php phtml php3 php4 php5 phps phpt',
	'file-perl': 'pl pm pod psgi cgi t',
	'file-c': 'c',
	'file-h': 'h hpp hh hxx h++ cuh',
	'file-cpp': 'cpp cc cxx c++ ipp tpp inl ixx cppm cu ino',
	'file-objc': 'm',
	'file-objcpp': 'mm',
	'file-csharp': 'cs csx',
	'file-fsharp': 'fs fsi fsx',
	'file-swift': 'swift swiftinterface',
	'file-go': 'go gotmpl tmpl gohtml',
	'file-rust': 'rs',
	'file-ruby': 'rb rake gemspec ru rbi jbuilder podspec erb rhtml',
	'file-lua': 'lua luau rockspec',
	'file-zig': 'zig zon',
	'file-odin': 'odin',
	'file-gdscript': 'gd',
	'file-godot': 'tscn tres godot import',
	'file-gdshader': 'gdshader gdshaderinc',
	'file-asm': 'asm s',
	'file-wgsl': 'wgsl wesl',
	'file-shader': 'shader hlsl hlsli cginc compute',
	'file-asciidoc': 'adoc asciidoc',
	'file-typst': 'typ',
	'file-d': 'd di',
	'file-gherkin': 'feature',
	'file-prisma': 'prisma',
	'file-slint': 'slint',
	'file-dart': 'dart',
	'file-elixir': 'ex exs',
	'file-erlang': 'erl hrl escript app.src',
	'file-gleam': 'gleam',
	'file-haskell': 'hs lhs hs-boot hsig',
	'file-ocaml': 'ml mli mll mly',
	'file-clojure': 'clj cljs cljc cljd edn bb',
	'file-julia': 'jl',
	'file-r': 'r rprofile',
	'file-nix': 'nix',
	'file-latex': 'tex ltx sty cls dtx ins bbx cbx bib',
	'file-docker': 'dockerfile containerfile',
	'file-makefile': 'mk mak make',
	'file-cmake': 'cmake',
	'file-bazel': 'bazel bzl',
	'file-terraform': 'tf tofu tfvars tfcomponent.hcl tfdeploy.hcl tftest.hcl tfmock.hcl tfquery.hcl',
	'file-hcl': 'hcl nomad pkr.hcl',
	'file-http': 'http rest',
	'file-regexp': 'regexp',
	'file-idl': 'idl',
	'file-binary': 'bin dat so dylib dll o a wasm pyc'
});

/** Kode sumber bahasa yang belum punya ikon jenis berkas. */
const KODE = new Set(['nim', 'wit', 'wat', 'sol', 'v', 'sv']);
const JINJA = new Set(['jinja', 'jinja2', 'j2']);
const UMUM: ReadonlySet<NamaIkon> = new Set(['file-text', 'file-unknown', 'file-code']);

/** Ikon untuk satu nama berkas (tanpa jalur). */
export function namaIkonBerkas(nama: string): NamaIkon {
	// Berkas yang dibangun `go test` sebagai uji: namanya peka huruf besar-kecil.
	if (/^[^._].*_test\.go$/.test(nama)) return 'file-go-test';
	const kecil = nama.toLowerCase();
	const dariNama = NAMA[kecil] ?? POLA.find(([re]) => re.test(kecil))?.[1];
	if (dariNama) return dariNama;

	const titik = kecil.lastIndexOf('.');
	// Tanpa akhiran — README, catatan, dsb. — dianggap teks.
	if (titik <= 0) return 'file-text';

	const akhiran = kecil.slice(titik + 1);
	// Templat Jinja2 memakai ikon dari apa yang dihasilkannya (`nginx.conf.j2`).
	if (JINJA.has(akhiran)) {
		const dalam = namaIkonBerkas(nama.slice(0, titik));
		if (!UMUM.has(dalam)) return dalam;
	}
	const sebelum = kecil.lastIndexOf('.', titik - 1);
	const akhiran2 = sebelum > 0 ? kecil.slice(sebelum + 1) : undefined;
	const ikon = (akhiran2 && AKHIRAN[akhiran2]) || AKHIRAN[akhiran];
	if (ikon) return ikon;
	return KODE.has(akhiran) ? 'file-code' : 'file-unknown';
}
