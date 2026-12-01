#include <QtTest>

#include "methods.h"

namespace {

const QString Page = QStringLiteral("/usr/share/nemo-transferengine/plugins/sharing/ChatShare.qml");

} // namespace

class TestMethods : public QObject
{
    Q_OBJECT

private Q_SLOTS:
    void eachEnabledSignalAccountIsAShareMethod()
    {
        const QList<AccountSummary> accounts{
            {21, QStringLiteral("signal"), true, QStringLiteral("Ada")},
            {22, QStringLiteral("signal"), false, QStringLiteral("Old")},
            {23, QStringLiteral("google"), true, QStringLiteral("Mail")},
        };

        const QList<SharingMethodInfo> methods = methodsFor(accounts);

        QCOMPARE(methods.size(), 1);
        QCOMPARE(methods[0].accountId(), quint32(21));
        QCOMPARE(methods[0].displayName(), QStringLiteral("Signal"));
        QCOMPARE(methods[0].subtitle(), QStringLiteral("Ada"));
        QCOMPARE(methods[0].methodId(), QStringLiteral("SignalShare"));
        QCOMPARE(methods[0].shareUIPath(), Page);
        QCOMPARE(methods[0].capabilities(), QStringList{QStringLiteral("*")});
        QVERIFY(methods[0].supportsMultipleFiles());
    }

    // Telegram shares go through Haze, from the same page.
    void eachEnabledTelegramAccountIsAShareMethod()
    {
        const QList<AccountSummary> accounts{
            {20, QStringLiteral("telegram"), true, QStringLiteral("+358401234567")},
            {24, QStringLiteral("telegram"), false, QStringLiteral("Old")},
        };

        const QList<SharingMethodInfo> methods = methodsFor(accounts);

        QCOMPARE(methods.size(), 1);
        QCOMPARE(methods[0].accountId(), quint32(20));
        QCOMPARE(methods[0].displayName(), QStringLiteral("Telegram"));
        QCOMPARE(methods[0].subtitle(), QStringLiteral("+358401234567"));
        QCOMPARE(methods[0].methodId(), QStringLiteral("TelegramShare"));
        QCOMPARE(methods[0].shareUIPath(), Page);
        QCOMPARE(methods[0].capabilities(), QStringList{QStringLiteral("*")});
        QVERIFY(methods[0].supportsMultipleFiles());
    }
};

QTEST_GUILESS_MAIN(TestMethods)
#include "tst_methods.moc"
