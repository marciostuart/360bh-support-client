# Preparação da submissão 360BH

## Conta e identidade

1. Entre em https://partner.microsoft.com/dashboard com a conta Microsoft do titular.
2. Abra a área de aplicativos Windows e registre a conta de desenvolvedor. Escolha a modalidade que corresponda ao titular e conclua a verificação solicitada pela Microsoft.
3. Reserve o nome Suporte 360BH, se disponível. Copie o nome de identidade do pacote e o identificador de editor fornecidos em identidade do produto.
4. Execute o workflow **Prepare 360BH Microsoft Store MSIX** com esses valores, uma versão crescente de quatro partes e o ID da compilação Windows correspondente.
5. Baixe o artefato MSIX e carregue-o na submissão da Store. O pacote de teste com identidade Support360BH.Test não serve para publicação.
6. Preencha a descrição e a URL de privacidade. Envie para certificação e aguarde a decisão.

## Descrição sugerida

Suporte 360BH é um aplicativo de assistência remota para atendimentos autorizados. O cliente informa seu ID ao agente de suporte. O acesso exige autenticação do agente e, por padrão, autorização local no dispositivo atendido. O aplicativo utiliza a infraestrutura de suporte 360BH.

Site de suporte https://suporte.360bh.cloud/

Privacidade https://suporte.360bh.cloud/privacidade.html

Termos https://suporte.360bh.cloud/termos.html

## Validação

O empacotamento com identidade de teste foi validado pelo MakeAppx. A certificação e a execução instalada pela Store ainda precisam ser verificadas. O Windows pode restringir instalação de serviços e drivers em pacotes MSIX. Verifique conexão, captura de tela, entrada, aceite local, transferência de arquivos e encerramento em uma instalação da Store antes de trocar o link público.

O download EXE direto permanece sujeito às decisões do SmartScreen. A Store assina pacotes MSIX aprovados. A aprovação e o comportamento de cada dispositivo dependem da Microsoft e das políticas locais.
