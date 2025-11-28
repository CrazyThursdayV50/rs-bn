use crate::signature::BinanceSigner;
use models::spot::order::OrderParams;
use utils::sign::signer::DataSigner;

const ED25519_PRIAVTE: &str = "-----BEGIN PRIVATE KEY-----
MC4CAQAwBQYDK2VwBCIEIMb3Z8Pqcqq+ppVtJV1jF5OWa/uabSMBpKLXN/JrxwLj
-----END PRIVATE KEY-----";

#[test]
fn test_ed25519() {
    const API_KEY: &str = "CAvIjXy3F44yW6Pou5k8Dy1swsYDWJZLeoK2r8G4cFDnE9nosRppc2eKc1T8TRTQ";
    const NOW: i64 = 1668481559918;

    let mut api = BinanceSigner::new_ed25519(API_KEY, ED25519_PRIAVTE)
        .inspect_err(|e| {
            panic!("Error creating API: {}", e);
        })
        .unwrap();

    api.set_now(|| NOW);

    let mut params = OrderParams::new_limit_sell("BTCUSDT", "1", "0.2");
    params.recv_window = Some("100".to_string());

    let result = api.sign(&params);

    assert_eq!(
        "apiKey=CAvIjXy3F44yW6Pou5k8Dy1swsYDWJZLeoK2r8G4cFDnE9nosRppc2eKc1T8TRTQ&newOrderRespType=ACK&price=0.2&quantity=1&recvWindow=100&side=SELL&symbol=BTCUSDT&timeInForce=GTC&timestamp=1668481559918&type=LIMIT",
        result.clone().unwrap().0
    );

    assert_eq!(
        "XEeR/8ax697rIKn2V/tyuAKOGrGeVLvG9IZgjeLuhuEnmq/HoLV3MSwUtNle20SLu3einWr7K7LZaXqz0S0IDA==",
        result.unwrap().1.as_str()
    );
}
