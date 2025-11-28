use crate::signature::BinanceSigner;
use models::spot::order::OrderParams;
use utils::sign::signer::DataSigner;

#[test]
fn test_hmac_sha256() {
    const API_KEY: &str = "vmPUZE6mv9SD5VNHk4HlWFsOr6aKE2zvsw0MuIgwCIPy6utIco14y7Ju91duEh8A";
    const SECRET: &str = "NhqPtmdSJYdKjVHjA7PZj4Mge3R5YNiP1e3UZjInClVN65XAbvqqM6A7H5fATj0j";
    const NOW: i64 = 1645423376532;

    let mut api = BinanceSigner::new_hmac(API_KEY, SECRET);
    api.set_now(|| NOW);

    let mut params = OrderParams::new_limit_sell("BTCUSDT", "0.01000000", "52000.00");
    params.recv_window = Some("100".to_string());

    let result = api.sign(&params);

    assert_eq!(
        "apiKey=vmPUZE6mv9SD5VNHk4HlWFsOr6aKE2zvsw0MuIgwCIPy6utIco14y7Ju91duEh8A&newOrderRespType=ACK&price=52000.00&quantity=0.01000000&recvWindow=100&side=SELL&symbol=BTCUSDT&timeInForce=GTC&timestamp=1645423376532&type=LIMIT",
        result.clone().unwrap().0
    );

    assert_eq!(
        "cc15477742bd704c29492d96c7ead9414dfd8e0ec4a00f947bb5bb454ddbd08a",
        result.unwrap().1.as_str()
    );
}
