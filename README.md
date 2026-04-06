Rust System Monitor

Monitor de recursos do sistema de alta performance, leve e intuitivo, construído do zero utilizando Rust e a biblioteca egui.

Este projeto foi desenvolvido para oferecer uma visão em tempo real da saúde do hardware (CPU, GPU, RAM, Discos e Rede), unindo a segurança de memória do Rust com uma interface gráfica (GUI) de baixo consumo de recursos.


Tecnologias e Conceitos

O monitor explora conceitos de integração direta com o sistema operacional e programação concorrente:

Eframe/Egui: Interface gráfica de modo imediato (Immediate Mode GUI) que garante alta taxa de atualização e eficiência de processamento.

Multithreading & Shared State: Utilização de Arc<Mutex<T>> para captura de dados da GPU e execução de testes de rede em background sem bloquear a interface principal.

Integração Windows (PowerShell): Extração de métricas de GPU através de contadores de performance do Windows, operando de forma invisível via flag CREATE_NO_WINDOW.

Networking em Tempo Real: Monitoramento de tráfego de entrada e saída por interface e ferramenta de teste de velocidade (Speedtest) multithread integrada.

System Invariants: Coleta de dados via crate sysinfo para gerenciamento de processos, memória e volumes de disco.


Funcionalidades
Monitoramento de CPU: Visualização do uso global e detalhamento individual por núcleo (Core) através de gráficos dinâmicos.

Monitoramento de GPU: Identificação do modelo de hardware e rastreamento de carga em tempo real.

Gerenciamento de Memória: Exibição da relação entre memória RAM total e utilizada em gigabytes.

Armazenamento: Listagem de unidades montadas com indicadores de progresso de ocupação de espaço.

Network Speedtest: Teste de largura de banda (Download/Upload) com sistema de preparação de 10 segundos para maior precisão nos resultados.

Temas Visuais: Suporte nativo para alternância entre modo claro e escuro (Dark/Light mode).


Estrutura do Projeto
A arquitetura do sistema é dividida para facilitar a manutenção e escalabilidade:

main.rs: Responsável pela inicialização das threads de captura, configuração de janelas nativas e instanciamento do app.

render.rs: Gerencia o loop de interface, a lógica de plotagem de gráficos e o motor de execução do teste de velocidade.

build.rs: Script de automação para embutir recursos binários do Windows, como o ícone do executável, de forma estática.


Como Executar
Via Executável Pronto:
Para facilitar o uso imediato, existe um executável pré-compilado disponível na pasta src (ou source) deste repositório. Basta baixar o arquivo system_monitor.exe e executá-lo. O ícone e todas as dependências de sistema já estão incorporados ao binário.

Compilação Manual:
Caso deseje compilar o projeto por conta própria para garantir a integridade do código ou realizar modificações, siga os passos abaixo (necessário ter o ambiente Rust instalado):

Clone o repositório para sua máquina local.

Abra o terminal na raiz do projeto.

Execute o comando de compilação otimizada:

cargo build --release

O executável final será gerado no diretório target/release/system_monitor.exe.

Observação: O uso da flag --release é indispensável para garantir a performance dos gráficos e a exatidão das métricas de rede.


Aprendizados

Durante o desenvolvimento, foram solucionados desafios técnicos relevantes em Rust:

Prevenção de Processos Fantasmas: Implementação de flags de criação de processo para evitar a abertura de janelas de console durante chamadas externas ao PowerShell.

Sincronização entre Threads e UI: Coordenação de atualizações assíncronas de rede com o ciclo de repintura da interface gráfica.

Recursos Nativos do Windows: Configuração de scripts de recursos para garantir que o binário final possua identidade visual profissional no sistema operacional.

Donate

Se este projeto foi útil para o seu aprendizado ou se você aprecia ferramentas de sistema de alta performance, considere apoiar o desenvolvimento de novos projetos.

PayPal para Doações: ghoracio075@gmail.com

Obrigado pela atenção.
