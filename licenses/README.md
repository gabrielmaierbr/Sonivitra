# Dados de terceiros

Para romanizar letras sem internet, o Sonivitra usa:

| Dados | Para quê | Licença | Aviso |
|---|---|---|---|
| UniDic 2.1.2 (UniDic Consortium), via Lindera | Leitura e separação de palavras em japonês | BSD de 3 cláusulas | [UniDic.txt](UniDic.txt) |
| CC-CEDICT (MDBG), versão MeCab do Lindera | Leitura em pinyin de palavras chinesas | CC BY-SA 4.0 | [CC-CEDICT.txt](CC-CEDICT.txt) |
| pinyin-data (crate `pinyin`) | Leitura de caracteres chineses soltos | MIT | <https://github.com/mozillazg/pinyin-data> |

Os dicionários de japonês e chinês (e as tabelas próprias do coreano e do cirílico) não vão no executável: são baixados à parte, quando o usuário liga essas línguas, de um pré-lançamento do repositório (montados por `scripts/romanization-packs.ps1`), cada um com o aviso da sua licença. São usados como vieram, sem alterações. As letras exibidas vêm do LRCLIB no momento do uso e não são distribuídas.
