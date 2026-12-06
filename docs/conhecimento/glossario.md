---
id: glossario
titulo: Glossário
tipo: glossario
status: confirmado
data: 2026-12-05
tags: [glossario, termos]
---

# Glossário

| Termo | Explicação |
|---|---|
| **API** | Porta oficial de um serviço para pedir dados ou ações pela internet. |
| **Web API** | API do Spotify para consultar e controlar a reprodução pela internet. Só consulta; não envia eventos. |
| **Polling** | Perguntar a intervalos regulares. O app pergunta ao Spotify a cada alguns segundos. |
| **progress_ms** | Posição dentro da faixa, em milissegundos. |
| **timestamp** (Spotify) | Hora da última mudança de estado (play, pausa, pulo, busca, troca de faixa). |
| **duration_ms** | Duração da faixa, em milissegundos. |
| **Client ID e client secret** | Identidade pública do app e a senha do app junto ao Spotify. O secret não pode ficar exposto. |
| **PKCE** | Forma de login para apps instalados que dispensa o client secret. |
| **Redirect URI** | Endereço para onde o Spotify devolve o usuário depois do login. Precisa bater exatamente com o cadastrado. |
| **Loopback** | Endereço local da própria máquina (`127.0.0.1`). É o único tipo de endereço que aceita HTTP. |
| **Modo de desenvolvimento** | Modo com até 5 usuários autorizados e dono com Premium. |
| **Cota estendida (Extended Quota)** | Permissão para mais usuários. Só para organizações com pelo menos 250 mil MAU. |
| **Cota (quota)** | Limite de chamadas contado por conta de desenvolvedor no modo de desenvolvimento. Erro `QUOTA_EXCEEDED`. |
| **Limite de taxa (rate limit)** | Limite de chamadas numa janela móvel de 30 s, por app. |
| **429 e Retry-After** | Erro de "muitas requisições". `Retry-After` indica quanto esperar. |
| **MAU** | Usuários ativos por mês. |
| **Spotify Content** | Tudo que o Spotify fornece pela API ou pela plataforma: metadados, capas, letras e áudio. |
| **Spotify Platform** | Ferramentas de desenvolvedor (APIs, SDKs, widgets), pela definição dos termos (II.12). |
| **Spotify Service** | O serviço, incluindo os aplicativos cliente como o desktop (II.13). |
| **Compliance Tips** | Página de dicas de conformidade da Spotify, com casos de uso proibidos. |
| **Developer Policy e Developer Terms** | Política e termos para quem desenvolve com o Spotify. |
| **Diretrizes do Usuário** | Regras para quem usa o serviço. Proíbem engenharia reversa e modificação. |
| **SMTC** | Sessão de mídia do Windows: o que o sistema expõe sobre a reprodução de um app. |
| **AppleScript e dicionário de script** | Forma de controlar e ler apps no Mac. O Spotify publica o próprio dicionário. |
| **MediaRemote** | Framework privado da Apple para o Now Playing. Restrito para apps de terceiros. |
| **MPRIS** | Padrão de controle de mídia no Linux (D-Bus). |
| **Spicetify** | Ferramenta que modifica o cliente do Spotify com extensões. Proibida para este uso. |
| **Web Playback SDK** | Biblioteca que faz o app tocar a música como um aparelho do Spotify. Exige Premium. |
| **Soloist** | Cliente oficial de linha de comando da Spotify (agosto de 2026), que aparece como dispositivo Connect. |
| **LRC e LRCLIB** | LRC é o formato de letra com marcações de tempo `[mm:ss.cc]`. LRCLIB é um site público e gratuito de letras nesse formato. |
| **Interpolação** | Estimar a posição entre duas leituras a partir da última posição e do tempo decorrido. |
| **Âncora** | Par (posição, instante) usado para estimar a posição agora. |
| **Latência e jitter** | Latência é o atraso até a informação chegar. Jitter é a variação desse atraso. |
| **Offset (ajuste)** | Quantos milissegundos a letra é adiantada (positivo) ou atrasada (negativo). |
| **Lei 9.610/1998** | Lei brasileira de direitos autorais. Trata de obras, traduções e cópias. |
| **Obra derivada** | Obra criada a partir de outra, como uma tradução. Depende de autorização do autor. |
| **Chaveiro (Keychain)** | Cofre de senhas do macOS. No Windows, o equivalente é o Gerenciador de Credenciais. |
| **Licença MIT, BSD, Apache, GPL, AGPL, LGPL, MPL** | Licenças de código aberto. Sem licença, o código fica com direitos reservados ao autor. |
