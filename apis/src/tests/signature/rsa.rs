use crate::signature::BinanceSigner;
use models::spot::order::OrderParams;
use utils::sign::signer::DataSigner;

const RSA_PRIVATE: &str = "
-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQDPYD+OGYl86tcm
IrafelVtg5VuoYW/mUdU7sKfQTpIxtlUtW7NUCHJidrBSR6OSG/4F54e//I4UgNj
27MjfIZxGFAABJd9q1aROfEdhZKtjkRUNTbBX0iVc7PLARTb11DDMUGgjl6xFePe
SQTMAyZB+lWssnf5KVkGQUnbXpAkxmklwwHEORYDoA9iw2BsFU2QiBepZMO08FKr
2JUaHj+4R5t2v/08K3O9TPIGOvDfwCtemwCPXnBnVB+u2viFZ/uZ5dUbtX3+5qhf
lYYABOLSMCJDCHJ3GyGgRq0L5ftps786KRjqSw1RSFSBZhGFuzbvH6dS3d9lELrN
FML1vus9AgMBAAECggEAMMF0B9R8tPQgu9xW+/U+3wXcDPvoTnT65p7Q/rDPA3vO
7oHOqHJR00i4OA/ZIYIp4xYobKjn2bJ8jg6CFlKJaE8bRfnOZTMyoefRxstYAjqL
2ZF+S2X70nl2uMCLFynPGOk8gQNgA3n+Tk10FYQbC1GQMY9vMhM01Unl06/uq1pW
43hAJDaD21s6YNhVPD6Em0XD+2AtbFs/M+4NJEgwdHbuIXOAUy9RDpqsQ03MU/bX
dbi/6DZLuCRfuwSUwAeHZr/zqp1mTqyqkyGeABykhwaab3stG2eOCLArtE4IlGc+
t201fvdpqZpapGfVFgk22JeAvah91Domv7hiHP+1mQKBgQD8gtn6EzbuhbSF1PSg
cYwX1zuXTUDPCUkpgnvsH35P8xNTf/qFPIrsQXqaXxD4a8Tqty1teaa0mpunKfXv
EPn+mcE/UR9cbyvi2AvCttVoR7qD8Aycl7LfEb92ut1muXc0hnRwlMzwniGSzn5W
2OfDZjjttOsS1tYOcO3B4U5FGQKBgQDSPcAvh4ccRmwSQbKFRSbK1ovtVglAViCL
j+CaTYm3B4KmZxEAeq4JdLTzDo8Ys5hwcLrM91WzddNI1U22RLh/Pr+qgRyrCWTH
fCmPBXAD6jPNBIpwr14zcRztUByS+Em/kg73geAkyFFl1DWWw92CWYxh6jA7NWEj
7Z0yvhKXxQKBgQDI2MvIvb/TuUX9rYVmmOp1jB06G5iRFTG8cq1fAy3VKeMVZ5Y8
pAtcIDkE0NkOv6nBiDH6Aek3fkKQlC+qGDbA7EtpsXzgaQzfQjkYh5T3fRY+G5Hs
fD0qcVN5fOjd7GeEv+2eHr1kJmNOAjE7owu1wHlHmb/hHEDm+6whqrQ3AQKBgQDH
E9Ps7a9hdcmVzAHoMh/WiCu9k+90rVlp7dZnJi7WUlVDjmrKAmDT8V/6m3mikUUy
i3xG45mSMmrcF6bbhd0SGG/TWyizSFTWlFqh5Cs6ecWNR9RzeYuAuIYErQwxmsvy
i7KCace97LUu8C/CUDtq17KXcPM0zYnrRG/LAbKHZQKBgEwK1fr1Y9suZxZ+SdPu
xCXlHjUDIb7UdEHvn6OgC8WSVo7yGMIXyJPjwTBDqOB2bdrUiu+vDVchcnSy9O5P
HRNmX50eIgYAqz+Q/MxjfYJV6B6/pgCDsD04jC5bacJRrRh1yD19PvzxpUtypSbk
rBPFvG0eO+mtoUFVvpgfiXjP
-----END PRIVATE KEY-----
";

#[test]
fn test_rsa() {
    const API_KEY: &str = "CAvIjXy3F44yW6Pou5k8Dy1swsYDWJZLeoK2r8G4cFDnE9nosRppc2eKc1T8TRTQ";
    const NOW: i64 = 1645423376532;

    let mut api = BinanceSigner::new_rsa(API_KEY, RSA_PRIVATE)
        .inspect_err(|e| {
            panic!("Error creating API: {}", e);
        })
        .unwrap();

    api.set_now(|| NOW);

    let mut params = OrderParams::new_limit_sell("BTCUSDT", "0.01000000", "52000.00");
    params.recv_window = Some("100".to_string());

    let result = api.sign(&params);

    assert_eq!(
        "apiKey=CAvIjXy3F44yW6Pou5k8Dy1swsYDWJZLeoK2r8G4cFDnE9nosRppc2eKc1T8TRTQ&newOrderRespType=ACK&price=52000.00&quantity=0.01000000&recvWindow=100&side=SELL&symbol=BTCUSDT&timeInForce=GTC&timestamp=1645423376532&type=LIMIT",
        result.clone().unwrap().0
    );

    assert_eq!(
        "QiVYv+X+cDNlNbUTmTcEY7CpSHYhh1pfu6sEEQXuy54jLM2EXmnu+gDpJuCcN5siWAxi3Z0NQoJ8y8ovyhsLdIa8JD0eVZTBMRh8UeICvt/l7kCUtQNh2junf6eHxtCkJlVsYcBntRMOwm65k3NPJyW77e/3DGiyETdGjoenNntzdBBJqeBYqhy8BX7+yTsVE7scJ38b4BkaqCazgs1+iVtQiob0aDzd393NitLyoZhMBPm8gWNjG4bmNqZlEYqFxevEbiZYDIdNxdStGMpT+s8k6LzIEof6vNG50BecXQJsR43sabx5vgP7D2ESjNfYweNRvjSUp5LlSZ9HHrVKAw==",
        result.unwrap().1.as_str()
    );
}
